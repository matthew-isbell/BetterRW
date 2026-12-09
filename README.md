# betterRW

A small Windows tray app that shows your PC's vitals and drives the little LCD screen on a Rosewill CPU heatsink.

- **Home:** CPU temperature and load, GPU temperature and load, network speed, and how full each drive is.
  Your hardware is detected when betterRW starts; nothing is set up for one particular PC.
- **Heatsink LCD:** design what the heatsink screen shows (a grid of tiles, your own picture, a clock, or off)
  with a live preview.
- **Starts with Windows** in the tray, and keeps the heatsink screen running with no window open.
- **Read-only:** it only reads sensors. It never changes fan speeds, voltages or anything else on the board.

It's a Rust ([Tauri 2](https://tauri.app)) app with a React page, under 2 MB to download, about 5 MB installed, and around 40 MB of memory
while running.

## What you need

| Requirement | What it's for |
|---|---|
| Windows 10 (1803 or newer) or 11, 64-bit | |
| **[PawnIO](https://pawnio.eu)** driver | For the CPU temperature. Also installed by [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor). |
| AMD Ryzen (Zen 1–5) or Intel Core (2nd generation or newer) | For the CPU temperature. Other CPUs still get load. |

Graphics cards are read automatically: NVIDIA through its driver's NVML, and AMD, Intel and any other card through
Windows, the same way Task Manager reads them. Load works on any card; the temperature shows when the card's
driver reports one, which most discrete cards do and many integrated GPUs don't. With more than one, betterRW
shows the one with the most video memory of its own.

### The heatsink screen

betterRW talks to the heatsink screen itself, over the USB serial port the screen shows up as. Rosewill's
software isn't needed. How the screen's protocol was worked out, and the commands betterRW never sends
(such as firmware updates), are in [docs/lcd-protocol.md](docs/lcd-protocol.md).

Only one program can drive the screen at a time. If Rosewill's own app is installed, quit it (including its tray
icon) and turn off its start-up entry: in **Task Manager → Startup apps**, find Rosewill's entry and **Disable**
it. If Rosewill's app does start, betterRW lets go of the screen within a few seconds and takes it back a few
seconds after Rosewill's app closes. It never closes Rosewill's app itself.

## Install

1. Download `betterRW_x.y.z_x64-setup.exe` from the [Releases](../../releases) page.
2. Run it. Windows may say **"Windows protected your PC"** because the installer isn't code-signed. Click
   **More info → Run anyway**.
3. Accept the administrator prompt. The installer puts betterRW in `C:\Program Files\betterRW` and
   sets up two scheduled tasks:
   - **betterRW (startup)** starts it in the tray when you sign in.
   - **betterRW** runs it with administrator rights, which reading the CPU temperature needs, without a
     prompt every time.
4. Open **betterRW** from the Start menu. From then on it starts by itself at sign-in.

Click the tray icon to open the window and right-click it to quit. Closing the window leaves it running in the
tray. Settings are saved in `%APPDATA%\betterRW`.

**Uninstall** from **Settings → Apps**. The uninstaller removes both scheduled tasks too.

### If something's missing

| What you see | What to do |
|---|---|
| "Sensors offline", and its tooltip mentions administrator rights | Start it from the Start menu shortcut (that goes through the scheduled task), or reinstall to recreate the tasks. |
| "Sensors offline", and its tooltip says PawnIO isn't installed | Install [PawnIO](https://pawnio.eu), then restart betterRW. |
| "The Rosewill app is using the heatsink screen" | Quit Rosewill's app from its tray icon. |
| The heatsink screen stays "Not found" | Check the heatsink's USB cable to the motherboard header. If the screen works with Rosewill's app but not here, see [Falling back to Rosewill's driver](#falling-back-to-rosewills-driver). |

### Falling back to Rosewill's driver

If betterRW's own connection doesn't work with your screen, it can use Rosewill's `LcdComm.dll` instead.
Install Rosewill's heatsink software (betterRW uses the copy in `C:\Program Files\Rosewill\`), quit it, then
run this once in PowerShell and restart betterRW:

```powershell
[Environment]::SetEnvironmentVariable('BETTERRW_LCD_DLL', '1', 'User')
```

To go back, run `[Environment]::SetEnvironmentVariable('BETTERRW_LCD_DLL', $null, 'User')`. Please open an issue
too, so the direct connection can be fixed for your screen.

## Build it yourself

You need [Node.js](https://nodejs.org) 22 or newer and [Rust](https://rustup.rs) (stable, with the MSVC
toolchain), plus Visual Studio's C++ build tools, which the Rust installer offers to set up.

```powershell
git clone <this repository>
cd betterRW
npm install
npm run package
```

The installer lands in `src-tauri\target\release\bundle\nsis\`.

### Developing

```powershell
cd src-tauri; cargo build --release; cd ..
.\dev.cmd
```

`dev.cmd` asks for administrator rights (for the CPU temperature), starts the Rust engine on port 5183 in front
of Vite on 5184, and opens `http://127.0.0.1:5183` with hot reload. Quit an installed betterRW first,
because they use the same port. The heatsink screen is driven directly. To try the `BETTERRW_LCD_DLL=1`
fallback while developing, copy `LcdComm.dll` into `src-tauri\resources\` (it's gitignored) or install
Rosewill's software.

### How it's laid out

```
src/                     the page (React + MUI)
  pages/                 Home, Heatsink LCD, Settings
  components/            common/, home/, lcd/
  hooks/                 small React hooks
  state/                 settings and live readings, shared through React context
  services/              talking to the engine
  model/                 what the readings mean: metrics, warnings, the screen's layouts
  utils/                 formatting, numbers, and a timer that keeps going in the background
src-tauri/src/
  main.rs                window, tray, start-up
  tasks.rs               the two scheduled tasks
  engine/                web server on 127.0.0.1:5183, settings, readings
    sensors/             CPU temperature through PawnIO: amd.rs (Ryzen), intel.rs (Core), read-only
    gpu/                 the graphics card: nvidia.rs (NVML), wddm.rs (any card, through Windows)
    lcd/                 the heatsink screen: what it shows (screens.rs, draw.rs, metrics.rs, images.rs) and
                         how it gets there (link.rs picks serial.rs, the screen's protocol, or dll.rs, Rosewill's DLL)
```

## Publishing a release

1. Bump `version` in `package.json` and `src-tauri/tauri.conf.json`.
2. Run `npm run package`.
3. Unsigned new programs often trip Microsoft Defender's machine-learning detections. Before publishing, submit
   the installer at [Microsoft's file submission page](https://www.microsoft.com/en-us/wdsi/filesubmission) as
   "software developer: incorrectly detected", and wait for the verdict. Code signing, for example through
   [SignPath Foundation](https://signpath.org), which is free for open source, or Azure Trusted Signing, stops
   most of this.
4. On GitHub, go to **Releases → Draft a new release**, create a tag like `v0.1.0`, and attach
   `src-tauri\target\release\bundle\nsis\betterRW_0.1.0_x64-setup.exe`. List its SHA-256 in the notes
   (`Get-FileHash <file>` in PowerShell) so people can check their download.

## Credits

- CPU temperature is read through [PawnIO](https://github.com/namazso/PawnIO) by namazso, using the
  `AMDFamily17` and `IntelMSR` modules (`src-tauri/pawnio/`) as shipped with LibreHardwareMonitor 0.9.6.
- The way Ryzen and Intel temperatures are read follows LibreHardwareMonitor's `Amd17Cpu` and `IntelCpu`.
- Not affiliated with Rosewill. The screen's protocol was worked out from Rosewill's `LcdComm.dll` for
  compatibility; no Rosewill code is included or distributed here.
