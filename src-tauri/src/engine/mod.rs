// betterRW's engine: the parts of betterRW that run in Rust, inside betterrw.exe.
// It lives in the tray program, so the heatsink screen keeps going with no window open.
pub mod gpu;
pub mod http;
pub mod lcd;
pub mod sensors;
pub mod settings;
pub mod system;
pub mod util;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The engine's web server, on 127.0.0.1: what the window talks to. Not RigView's 5180, so both can run.
pub const PORT: u16 = 5183;

pub struct Engine {
    /// While developing: the port of Vite's server, which serves the page with hot reload. Otherwise the page
    /// comes from dist/.
    pub vite: Option<u16>,
    pub dist: PathBuf,
    pub system: Mutex<system::SysState>,
    pub sensors: Mutex<sensors::SensorState>,
    pub settings: settings::Settings,
    pub lcd: lcd::Lcd,
}

/// Where betterRW's files are.
#[derive(Clone, Debug)]
pub struct Paths {
    /// The built page.
    pub dist: PathBuf,
    /// settings.json.
    pub data: PathBuf,
    /// Rosewill's LcdComm.dll, used only when BETTERRW_LCD_DLL=1 asks for it.
    pub lcd_dll: PathBuf,
}

impl Paths {
    /// Installed: dist\ sits next to betterrw.exe. Developing: the folder holding package.json
    /// (BETTERRW_HOME, or the nearest one above the exe). The data folder is BETTERRW_DATA or %APPDATA%\betterRW.
    pub fn find() -> Result<Paths, String> {
        let data = match std::env::var_os("BETTERRW_DATA") {
            Some(d) => PathBuf::from(d),
            None => PathBuf::from(std::env::var_os("APPDATA").ok_or("APPDATA isn't set.")?).join("betterRW"),
        };
        std::fs::create_dir_all(&data).map_err(|e| format!("Could not create {}: {e}", data.display()))?;

        let exe = std::env::current_exe().map_err(|e| format!("Could not find betterrw.exe: {e}"))?;
        let exe_dir = exe.parent().ok_or("Could not find betterrw.exe's folder.")?;
        let (dist, lcd_dll) = if exe_dir.join("dist").join("index.html").exists() {
            (exe_dir.join("dist"), exe_dir.join("LcdComm.dll"))
        } else {
            let root = match std::env::var_os("BETTERRW_HOME") {
                Some(h) => PathBuf::from(h),
                None => exe
                    .ancestors()
                    .find(|d| d.join("package.json").exists())
                    .map(Path::to_path_buf)
                    .ok_or("Could not find the betterRW folder.")?,
            };
            (root.join("dist"), root.join("src-tauri").join("resources").join("LcdComm.dll"))
        };
        // Rosewill's DLL is only for the BETTERRW_LCD_DLL=1 fallback, and isn't shipped: without a copy beside the
        // exe (or in src-tauri/resources while developing), it's the one Rosewill's own app installed.
        let lcd_dll = if lcd_dll.exists() { lcd_dll } else { util::program_files().join("Rosewill").join("LcdComm.dll") };
        Ok(Paths { dist, data, lcd_dll })
    }
}

/// Binds 127.0.0.1:`port` (failing straight away if something else has it), then starts the engine and serves.
pub async fn run(paths: Paths, port: u16, vite_port: Option<u16>) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let engine = Arc::new(Engine {
        vite: vite_port,
        dist: paths.dist.clone(),
        system: Mutex::default(),
        sensors: Mutex::new(sensors::SensorState::new()),
        settings: settings::Settings::new(paths.data.join("settings.json")),
        lcd: lcd::Lcd::new(),
    });
    system::start(engine.clone());
    sensors::start(engine.clone());
    lcd::start(engine.clone(), paths.lcd_dll.clone());
    axum::serve(listener, http::router(engine)).await
}
