// BetterRW's desktop shell.
//
// It runs BetterRW's engine (engine/: web server, CPU and GPU readings, the heatsink screen), shows the
// app in a window, and lives in the tray. The engine drives the heatsink screen on its own, so closing the
// window unloads it (freeing its memory) while BetterRW keeps running in the tray; the tray icon opens it
// again. "Quit BetterRW" in the tray menu stops everything. BetterRW only reads the sensors.
//
//   betterrw.exe               open the window
//   betterrw.exe --tray        start in the tray only, with no window loaded (used at login)
//   betterrw.exe --engine [port] [vite-port]
//                                   only the engine, with no window or tray (development)
//   betterrw.exe --register    create the scheduled tasks below (the installer runs this); exit code 0 or 1
//   betterrw.exe --unregister  remove them (the uninstaller runs this)
//
// BetterRW needs administrator rights for CPU temperature. Started without them, it asks the
// "BetterRW" scheduled task to start it instead (the task runs with highest privileges, so there is no
// prompt). Without that task, it carries on with what it can read.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod tasks;

use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use engine::util::is_admin;
use engine::{Paths, PORT};

/// Why BetterRW can't show itself, if it can't: no BetterRW folder, or the engine couldn't start.
#[derive(Clone, Default)]
struct Problem(Arc<Mutex<Option<String>>>);

impl Problem {
    fn set(&self, msg: String) {
        *self.0.lock().unwrap() = Some(msg);
    }
    fn get(&self) -> Option<String> {
        self.0.lock().unwrap().clone()
    }
}

fn server_up() -> bool {
    TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], PORT)), Duration::from_millis(250)).is_ok()
}

fn app_url() -> Url {
    Url::parse(&format!("http://127.0.0.1:{PORT}/")).expect("valid url")
}

/// Shows the window, loading it again if it was closed. Building a window waits on the event loop, so this
/// runs on its own thread (calling it from a tray or menu handler directly would deadlock).
fn show_main(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
            return;
        }
        let problem = app.try_state::<Problem>().map(|p| p.inner().clone()).unwrap_or_default();
        let _ = open_window(&app, problem); // fails only if another click opened it a moment ago
    });
}

/// Opens the window: straight onto the app if the engine is answering, otherwise on the "Starting…"
/// page until it does (or with the problem that stops it).
fn open_window(app: &AppHandle, problem: Problem) -> tauri::Result<()> {
    let ready = problem.get().is_none() && server_up();
    let url = if ready { WebviewUrl::External(app_url()) } else { WebviewUrl::App("index.html".into()) };
    let win = WebviewWindowBuilder::new(app, "main", url)
        .title("BetterRW")
        .inner_size(1440.0, 940.0)
        .min_inner_size(960.0, 640.0)
        .center()
        .build()?;
    if ready {
        let _ = win.set_focus();
    } else {
        navigate_when_up(win, problem);
    }
    Ok(())
}

/// Shows the app in the window once the engine answers.
fn navigate_when_up(win: WebviewWindow, problem: Problem) {
    std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(45);
        while !server_up() {
            let msg = problem.get().or_else(|| (Instant::now() > deadline).then(|| "The BetterRW engine did not start.".into()));
            if let Some(msg) = msg {
                // In place of the "Starting…" page's text.
                let _ = win.eval(format!("document.querySelector('.box').textContent = {msg:?}"));
                return;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let _ = win.navigate(app_url());
    });
}

/// `betterrw.exe --engine [port] [vite-port]`: only the engine, with no window or tray. For development
/// (in front of Vite, given Vite's port) and testing next to a running BetterRW. With no Vite port, the
/// page comes from dist/.
fn engine_only(args: &[String]) {
    let port = args.get(2).and_then(|p| p.parse().ok()).unwrap_or(PORT);
    let vite = args.get(3).and_then(|p| p.parse().ok());
    let paths = match Paths::find() {
        Ok(p) => p,
        Err(e) => return eprintln!("BetterRW engine: {e}"),
    };
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    tauri::async_runtime::set(rt.handle().clone());
    if let Err(e) = rt.block_on(engine::run(paths, port, vite)) {
        eprintln!("BetterRW engine: {e}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--register") => match tasks::register() {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        Some("--unregister") => {
            tasks::unregister();
            std::process::exit(0);
        }
        Some("--engine") => return engine_only(&args),
        _ => {}
    }
    let tray_only = args.iter().any(|a| a == "--tray");

    // The task starts BetterRW again, with admin rights.
    if !is_admin() && std::env::var_os("BETTERRW_NO_ELEVATE").is_none() && tasks::run(if tray_only { tasks::TASK_TRAY } else { tasks::TASK_OPEN }) {
        return;
    }

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .setup(move |app| {
            // The engine. If it can't start (no BetterRW folder, or another program has the port), say so in the window.
            let problem = Problem::default();
            app.manage(problem.clone());
            match Paths::find() {
                Ok(paths) => {
                    let p = problem.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(e) = engine::run(paths, PORT, None).await {
                            p.set(format!("BetterRW could not start its web server on port {PORT}: {e}. Is another BetterRW already running?"));
                        }
                    });
                }
                Err(e) => problem.set(e),
            }

            // At login BetterRW starts in the tray with no window loaded: the engine runs the heatsink screen alone.
            if !tray_only {
                open_window(app.handle(), problem)?;
            }

            // The tray icon: click to open, right-click for the menu.
            let open = MenuItem::with_id(app, "open", "Open BetterRW", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit BetterRW", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let menu = Menu::with_items(app, &[&open, &sep, &quit])?;
            let tip = if is_admin() { "BetterRW" } else { "BetterRW (no admin rights: CPU temperature unavailable)" };
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().cloned().expect("app icon"))
                .tooltip(tip)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                        show_main(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("BetterRW failed to start");

    app.run(|_app, event| {
        // Closing the window unloads it; the last window closing would end the app, but BetterRW stays in
        // the tray instead. Quit asks with a code.
        if let RunEvent::ExitRequested { code: None, api, .. } = event {
            api.prevent_exit();
        }
    });
}
