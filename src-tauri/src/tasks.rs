// betterRW's two scheduled tasks, which let it run with administrator rights (needed to read the CPU's
// temperature) without a prompt each time:
//   "betterRW (startup)"  starts betterRW in the tray when you log in
//   "betterRW"            runs betterrw.exe with admin rights; a plain start asks this task to start it
//                              instead
// The installer creates them (`betterrw.exe --register`) and the uninstaller removes them (`--unregister`).
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

pub const TASK_OPEN: &str = "betterRW";
pub const TASK_TRAY: &str = "betterRW (startup)";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn schtasks(args: &[&str]) -> bool {
    Command::new("schtasks")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .is_ok_and(|s| s.success())
}

/// Asks Windows to run one of betterRW's tasks. False if the task doesn't exist (or couldn't start).
pub fn run(name: &str) -> bool {
    schtasks(&["/Run", "/TN", name])
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A task that runs `exe args` as `user` with the highest rights the user has: no time limit, on battery
/// too, and a second copy may start (that's how opening betterRW while it's in the tray shows its window).
fn task_xml(description: &str, user: &str, at_logon: bool, exe: &Path, args: &str) -> String {
    let user = xml_escape(user);
    let trigger = if at_logon {
        format!("<LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId><Delay>PT10S</Delay></LogonTrigger>")
    } else {
        String::new()
    };
    let dir = exe.parent().unwrap_or(exe);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Description>{desc}</Description></RegistrationInfo>
  <Triggers>{trigger}</Triggers>
  <Principals>
    <Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>Parallel</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <StartWhenAvailable>true</StartWhenAvailable>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>5</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec><Command>"{exe}"</Command><Arguments>{args}</Arguments><WorkingDirectory>{dir}</WorkingDirectory></Exec>
  </Actions>
</Task>"#,
        desc = xml_escape(description),
        exe = xml_escape(&exe.display().to_string()),
        dir = xml_escape(&dir.display().to_string()),
    )
}

/// Creates (or replaces) both tasks for the current user, pointing at this betterrw.exe. Needs admin rights.
pub fn register() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let user = match (std::env::var("USERDOMAIN"), std::env::var("USERNAME")) {
        (Ok(d), Ok(u)) => format!("{d}\\{u}"),
        (_, Ok(u)) => u,
        _ => return Err("Couldn't tell which user to set betterRW up for.".into()),
    };
    let tasks = [
        (TASK_TRAY, "Starts betterRW in the tray at login, with admin rights for the CPU temperature.", true, "--tray"),
        (TASK_OPEN, "Opens betterRW with admin rights. betterrw.exe and its Start menu shortcut use this.", false, ""),
    ];
    for (name, desc, at_logon, args) in tasks {
        // schtasks reads task XML as UTF-16.
        let xml = task_xml(desc, &user, at_logon, &exe, args);
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend(xml.encode_utf16().flat_map(u16::to_le_bytes));
        let file = std::env::temp_dir().join(format!("betterrw-task-{}.xml", std::process::id()));
        std::fs::write(&file, bytes).map_err(|e| e.to_string())?;
        let ok = schtasks(&["/Create", "/F", "/TN", name, "/XML", &file.to_string_lossy()]);
        let _ = std::fs::remove_file(&file);
        if !ok {
            return Err(format!("Couldn't create the \"{name}\" task."));
        }
    }
    Ok(())
}

/// Removes both tasks (missing ones are fine).
pub fn unregister() {
    for name in [TASK_TRAY, TASK_OPEN] {
        schtasks(&["/Delete", "/F", "/TN", name]);
    }
}
