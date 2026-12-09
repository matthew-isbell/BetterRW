// BetterRW's web server on 127.0.0.1:5183. The window talks to this.
// It answers the API and serves the page (dist/); while developing, the page comes from Vite instead.
use std::sync::Arc;
use std::time::Duration;

use axum::body::{to_bytes, Body, Bytes};
use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::{system, Engine};

type Shared = State<Arc<Engine>>;

/// The largest request body: settings with a full-size picture in them fit easily.
const MAX_BODY: usize = 16 * 1024 * 1024;
/// Headers about the connection itself, which a proxy doesn't pass on.
const HOP: [HeaderName; 3] = [header::CONNECTION, header::CONTENT_LENGTH, header::TRANSFER_ENCODING];

fn with_headers(body: impl IntoResponse, content_type: HeaderValue, cache: &'static str) -> Response {
    let mut r = body.into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, content_type);
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    r
}

fn json_response(status: StatusCode, body: Value) -> Response {
    with_headers((status, body.to_string()), HeaderValue::from_static("application/json"), "no-store")
}

fn ok(body: Value) -> Response {
    json_response(StatusCode::OK, body)
}

fn fail(status: StatusCode, msg: &str) -> Response {
    json_response(status, json!({ "ok": false, "error": msg }))
}

fn content_type_is(headers: &HeaderMap, prefix: &str) -> bool {
    headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with(prefix))
}

fn parse(body: &Bytes) -> Value {
    serde_json::from_slice(body).unwrap_or(Value::Null)
}

/* ---------- /api/settings ---------- */

async fn settings_put(State(e): Shared, headers: HeaderMap, body: Bytes) -> Response {
    if !content_type_is(&headers, "application/json") {
        return json_response(StatusCode::UNSUPPORTED_MEDIA_TYPE, json!({ "ok": false }));
    }
    let v = parse(&body);
    if !v.is_object() || !v["lcd"].is_object() {
        return fail(StatusCode::BAD_REQUEST, "expected the settings object");
    }
    match e.settings.replace(v) {
        Ok(()) => {
            e.lcd.wake();
            ok(json!({ "ok": true }))
        }
        Err(err) => fail(StatusCode::INTERNAL_SERVER_ERROR, &format!("Couldn't save settings: {err}")),
    }
}

/* ---------- /api/lcd: the heatsink screen ---------- */

// The frames the screen shows, as a live picture (an <img> shows this stream as it arrives).
async fn lcd_stream(State(e): Shared) -> Response {
    let rx = e.lcd.subscribe();
    // The window's browser (Chromium) only shows a part once the one after it starts arriving. So when no new frame
    // follows soon, the last one goes again; otherwise a screen that stops changing (a picture) would show the
    // frame before it.
    let frames = futures_util::stream::unfold((rx, None::<Bytes>), |(mut rx, unpushed)| async move {
        loop {
            match &unpushed {
                Some(last) => match tokio::time::timeout(Duration::from_millis(150), rx.changed()).await {
                    Err(_) => return Some((Ok::<_, std::convert::Infallible>(last.clone()), (rx, None))),
                    Ok(changed) => changed.ok()?,
                },
                None => rx.changed().await.ok()?,
            }
            let jpg = rx.borrow_and_update().clone();
            if jpg.is_empty() {
                continue;
            }
            // Each part ends with the next boundary.
            let mut part = format!("Content-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n", jpg.len()).into_bytes();
            part.extend_from_slice(&jpg);
            part.extend_from_slice(b"\r\n--frame\r\n");
            let part = Bytes::from(part);
            return Some((Ok(part.clone()), (rx, Some(part))));
        }
    });
    let start = futures_util::stream::once(async { Ok::<_, std::convert::Infallible>(Bytes::from_static(b"--frame\r\n")) });
    let body = Body::from_stream(futures_util::StreamExt::chain(start, frames));
    with_headers(body, HeaderValue::from_static("multipart/x-mixed-replace; boundary=frame"), "no-store")
}

/* ---------- the page ---------- */

fn content_type(path: &std::path::Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

// The built app (dist/), with the app's own pages falling back to index.html. While developing, Vite serves it.
async fn page(State(e): Shared, req: Request) -> Response {
    if let Some(vite) = &e.vite {
        return proxy(*vite, req).await;
    }
    let path = req.uri().path().to_string();
    if path.starts_with("/api/") {
        return json_response(StatusCode::NOT_FOUND, json!({ "error": "not found" }));
    }
    let rel = path.trim_start_matches('/');
    // Nothing outside dist/: no "..", no drive letters or other roots.
    if rel.split(['/', '\\']).any(|p| p == ".." || p.contains(':')) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let index = e.dist.join("index.html");
    let file = e.dist.join(rel);
    let file = if rel.is_empty() || file.is_dir() { index.clone() } else { file };
    let (file, body, hashed) = match tokio::fs::read(&file).await {
        Ok(body) => (file, body, rel.starts_with("assets/")),
        Err(_) => match tokio::fs::read(&index).await {
            Ok(body) => (index, body, false),
            Err(_) => return (StatusCode::NOT_FOUND, "BetterRW's page isn't built. Run npm run build in the BetterRW folder.").into_response(),
        },
    };
    let cache = if hashed { "public, max-age=31536000, immutable" } else { "no-cache" };
    with_headers(Body::from(body), HeaderValue::from_static(content_type(&file)), cache)
}

// Passes a request on to Vite as HTTP/1.0, so the answer comes back whole (no chunks) and the connection closes.
async fn proxy(vite: u16, req: Request) -> Response {
    let (parts, body) = req.into_parts();
    let path = parts.uri.path_and_query().map(|p| p.as_str()).unwrap_or("/");
    let Ok(body) = to_bytes(body, MAX_BODY).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    let mut ask = format!("{} {path} HTTP/1.0\r\nHost: 127.0.0.1:{vite}\r\nContent-Length: {}\r\n", parts.method, body.len()).into_bytes();
    for (k, v) in parts.headers.iter().filter(|(k, _)| *k != header::HOST && !HOP.contains(k)) {
        ask.extend_from_slice(format!("{k}: ").as_bytes());
        ask.extend_from_slice(v.as_bytes());
        ask.extend_from_slice(b"\r\n");
    }
    ask.extend_from_slice(b"\r\n");
    ask.extend_from_slice(&body);
    let mut answer = Vec::new();
    let got = async {
        let mut conn = tokio::net::TcpStream::connect(("127.0.0.1", vite)).await?;
        conn.write_all(&ask).await?;
        conn.read_to_end(&mut answer).await
    }
    .await;
    let Some(end) = got.ok().and_then(|_| answer.windows(4).position(|w| w == b"\r\n\r\n")) else {
        return (StatusCode::BAD_GATEWAY, "The development server (npm run dev) isn't answering.").into_response();
    };
    let head = String::from_utf8_lossy(&answer[..end]).into_owned();
    let mut lines = head.split("\r\n");
    let status = lines.next().and_then(|l| l.split(' ').nth(1)).and_then(|c| c.parse().ok()).unwrap_or(StatusCode::BAD_GATEWAY);
    let mut r = Response::new(Body::from(answer[end + 4..].to_vec()));
    *r.status_mut() = status;
    for (k, v) in lines.filter_map(|l| l.split_once(':')) {
        if let (Ok(k), Ok(v)) = (HeaderName::from_bytes(k.trim().as_bytes()), HeaderValue::from_str(v.trim())) {
            if !HOP.contains(&k) {
                r.headers_mut().append(k, v);
            }
        }
    }
    r
}

pub fn router(engine: Arc<Engine>) -> Router {
    Router::new()
        .route("/api/stats", get(|State(e): Shared| async move { ok(system::snapshot_full(&e)) }))
        .route(
            "/api/settings",
            get(|State(e): Shared| async move { ok(json!({ "settings": e.settings.saved() })) }).put(settings_put),
        )
        .route("/api/lcd/stream", get(lcd_stream))
        .fallback(page)
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(engine)
}
