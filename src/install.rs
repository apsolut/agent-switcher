//! "Install Agent Switchyard": copies the running program to the user's Programs folder and
//! adds a Start menu shortcut (and optionally a desktop one). Only for this Windows user; no
//! admin. Running the installed copy means rebuilding the project no longer hits a locked file.

use std::path::PathBuf;
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

fn programs_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("Programs")
}

pub fn install_dir() -> PathBuf {
    programs_dir().join("AgentSwitchyard")
}

pub fn installed_exe() -> PathBuf {
    install_dir().join("AgentSwitchyard.exe")
}

fn start_menu_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("Microsoft").join("Windows").join("Start Menu").join("Programs"))
}

fn start_menu_link() -> Option<PathBuf> {
    start_menu_dir().map(|d| d.join("Agent Switchyard.lnk"))
}

fn desktop_link() -> Option<PathBuf> {
    dirs::desktop_dir().map(|d| d.join("Agent Switchyard.lnk"))
}

/// The version the installed copy reported when it was installed (version.txt beside it).
pub fn installed_version() -> Option<String> {
    std::fs::read_to_string(install_dir().join("version.txt")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn is_installed() -> bool {
    installed_exe().is_file()
}

pub fn running_installed_copy() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.canonicalize().ok())
        .zip(installed_exe().canonicalize().ok())
        .map(|(a, b)| a == b)
        .unwrap_or(false)
}

fn make_shortcut(link: &PathBuf, target: &PathBuf) -> Result<(), String> {
    // WScript.Shell is the standard way to write a .lnk; PowerShell ships with Windows.
    let esc = |p: &PathBuf| p.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath='{}'; $s.WorkingDirectory='{}'; $s.IconLocation='{},0'; $s.Description='Agent Switchyard'; $s.Save()",
        esc(link),
        esc(target),
        esc(&target.parent().map(|p| p.to_path_buf()).unwrap_or_default()),
        esc(target)
    );
    let mut c = Command::new("powershell");
    c.args(["-NoProfile", "-NonInteractive", "-Command", &script]).stdin(Stdio::null());
    #[cfg(windows)]
    c.creation_flags(0x0800_0000);
    let o = c.output().map_err(|e| format!("Could not start PowerShell: {e}"))?;
    if o.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

/// Copies this program into place and writes the shortcuts. Returns what was done.
pub fn install(desktop: bool) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = install_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    let target = installed_exe();
    if !running_installed_copy() {
        // An open installed copy can't be overwritten, but it can be moved aside.
        if target.exists() && std::fs::copy(&exe, &target).is_err() {
            let old = dir.join(format!("AgentSwitchyard-old-{}.exe", crate::model::now()));
            std::fs::rename(&target, &old).map_err(|e| format!("Close Agent Switchyard first ({e})"))?;
        }
        std::fs::copy(&exe, &target).map_err(|e| format!("Could not copy the program: {e}"))?;
    }
    let _ = std::fs::write(dir.join("version.txt"), env!("CARGO_PKG_VERSION"));
    let mut done = vec![format!("Installed version {} to {}", env!("CARGO_PKG_VERSION"), target.display())];
    if let Some(link) = start_menu_link() {
        make_shortcut(&link, &target)?;
        done.push("added to the Start menu".into());
    }
    if desktop {
        if let Some(link) = desktop_link() {
            make_shortcut(&link, &target)?;
            done.push("added a desktop shortcut".into());
        }
    }
    // Leftover copies from earlier updates.
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with("AgentSwitchyard-old-") {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Ok(done.join(", "))
}

/// Removes the shortcuts and the installed copy (when it isn't the one running).
pub fn uninstall() -> Result<String, String> {
    for l in [start_menu_link(), desktop_link()].into_iter().flatten() {
        if l.exists() {
            let _ = std::fs::remove_file(&l);
        }
    }
    if running_installed_copy() {
        return Ok("Removed the shortcuts. Close this copy, then delete the AgentSwitchyard folder in your Programs folder.".into());
    }
    if install_dir().exists() {
        std::fs::remove_dir_all(install_dir()).map_err(|e| e.to_string())?;
    }
    Ok("Removed Agent Switchyard and its shortcuts. Your chats are kept.".into())
}

// The app's earlier name. An installed copy under it stays until the person removes it.

fn old_dir() -> PathBuf {
    programs_dir().join("AgentDesk")
}

fn old_links() -> Vec<PathBuf> {
    [start_menu_dir().map(|d| d.join("Agent Desk.lnk")), dirs::desktop_dir().map(|d| d.join("Agent Desk.lnk"))]
        .into_iter()
        .flatten()
        .collect()
}

/// A copy installed under the old name "Agent Desk" (folder or shortcut still there).
pub fn old_copy_present() -> bool {
    old_dir().join("AgentDesk.exe").is_file() || old_links().iter().any(|l| l.exists())
}

/// Removes the copy installed under the old name and its shortcuts. Saved chats are not touched.
pub fn remove_old_copy() -> Result<String, String> {
    for l in old_links() {
        if l.exists() {
            let _ = std::fs::remove_file(&l);
        }
    }
    let dir = old_dir();
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("Close Agent Desk first, then try again ({e})"))?;
    }
    Ok("Removed the old Agent Desk copy and its shortcuts. Your chats are kept.".into())
}
