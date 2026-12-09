# BetterRW

A small read-only Windows tray app that shows your PC's vitals and drives the little LCD screen on a Rosewill CPU heatsink.

- **Home:** CPU temperature and load, GPU temperature and load, network speed, and how full each drive is.
  Your hardware is detected when BetterRW starts; nothing is set up for one particular PC. CPU temperature
  works on AMD Ryzen and Intel Core (2nd gen or newer).
- **Heatsink LCD:** design what the heatsink screen shows (a grid of tiles, your own picture, a clock, or off)
  with a live preview.
- **Starts with Windows** in the tray, and keeps the heatsink screen running with no window open.

It's a Rust ([Tauri 2](https://tauri.app)) app with a React page, about 5 MB to download, about 5 MB installed, and around 40 MB of memory
while running.

Rosewill's RW executable was only able to be found through a google drive link, and that was only found on a business card inside the heatsink box. The software itself was made in C# (ew) and was extremely difficult to work with. I knew that React had some really nice MUI components that were free to use, so I built a webapp with them and used Tauri 2 to keep it lightweight. The end result is a really nice and easy to use application.

Tested on FROSTMAX 360 LCD. This should work on other Rosewill devices as well, but let me know if it doesn't and I can take a look.

## Before
<img width="1433" height="1025" alt="image" src="https://github.com/user-attachments/assets/69476acd-ead2-413c-bc17-74fa7cc162e8" />
<img width="1436" height="1021" alt="image" src="https://github.com/user-attachments/assets/1d2fb368-f689-4623-b27e-a398b2a96acc" />

## After
<img width="1432" height="931" alt="image" src="https://github.com/user-attachments/assets/b028e3d4-0e3c-4777-b9b1-8754a41519f3" />
<img width="1429" height="932" alt="image" src="https://github.com/user-attachments/assets/b57ab84d-6322-455d-b8fa-7e0ed91bdfa6" />


## Install

1. Download `BetterRW_x.y.z_x64-setup.exe` from the [Releases](../../releases) page.
2. Run it. Windows may say **"Windows protected your PC"** because the installer isn't code-signed. Click
   **More info → Run anyway**.
3. Accept the administrator prompt. The installer puts BetterRW in `C:\Program Files\BetterRW`, installs
   the PawnIO driver if it's missing, and sets up two scheduled tasks:
   - **BetterRW (startup)** starts it in the tray when you sign in.
   - **BetterRW** runs it with administrator rights, which reading the CPU temperature needs, without a
     prompt every time.
4. Open **BetterRW** from the Start menu. From then on it starts by itself at sign-in.

If Rosewill's RW app is installed, quit it and turn it off in **Task Manager → Startup apps**; only one
program can drive the screen.

## Build it yourself

You need [Node.js](https://nodejs.org) 22 or newer and [Rust](https://rustup.rs) (stable, with the MSVC
toolchain), plus Visual Studio's C++ build tools, which the Rust installer offers to set up.

```powershell
git clone <this repository>
cd BetterRW
npm install
npm run package
```

## Credits

- CPU temperature is read through [PawnIO](https://github.com/namazso/PawnIO) by namazso, using the
  `AMDFamily17` and `IntelMSR` modules (`src-tauri/pawnio/`) as shipped with LibreHardwareMonitor 0.9.6.
  The installer carries PawnIO's official setup (`src-tauri/pawnio/PawnIO_setup.exe`, version 2.2.0) unmodified,
  as its author allows. PawnIO is GPL-2.0; its source is at [namazso/PawnIO](https://github.com/namazso/PawnIO)
  and its releases at [namazso/PawnIO.Setup](https://github.com/namazso/PawnIO.Setup).
- The way Ryzen and Intel temperatures are read follows LibreHardwareMonitor's `Amd17Cpu` and `IntelCpu`.
- Not affiliated with Rosewill. The screen's protocol was worked out from Rosewill's `LcdComm.dll` for
  compatibility; no Rosewill code is included or distributed here.
