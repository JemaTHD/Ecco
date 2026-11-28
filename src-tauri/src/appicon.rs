//! App icon picker (Ocean, Mint, Black gold).
//! The installer writes the choice to `icon.txt` next to the exe; the app can change it later.

use std::path::PathBuf;

use tauri::image::Image;
use tauri::{AppHandle, Manager};

pub const CHOICES: [&str; 3] = ["ocean", "menthe", "or"];

fn choice_file() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("icon.txt"))
}

pub fn current() -> String {
    choice_file()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| CHOICES.contains(&s.as_str()))
        .unwrap_or_else(|| "ocean".into())
}

pub fn png(choice: &str) -> &'static [u8] {
    match choice {
        "menthe" => include_bytes!("../app-icons/ecco-menthe-256.png"),
        "or" => include_bytes!("../app-icons/ecco-or-256.png"),
        _ => include_bytes!("../app-icons/ecco-ocean-256.png"),
    }
}

pub fn image(choice: &str) -> Image<'static> {
    Image::from_bytes(png(choice)).expect("embedded icon")
}

/// Window and taskbar icon.
pub fn apply_window(app: &AppHandle, choice: &str) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_icon(image(choice));
    }
}

pub fn set(app: &AppHandle, choice: &str) -> anyhow::Result<()> {
    if !CHOICES.contains(&choice) {
        anyhow::bail!("icône inconnue : {choice}");
    }
    if let Some(p) = choice_file() {
        std::fs::write(p, choice)?;
    }
    apply_window(app, choice);
    crate::tray::set_icon(app, image(choice));
    update_shortcuts(choice);
    Ok(())
}

/// Updates the icon of the Desktop and Start menu shortcuts created by the installer.
#[cfg(windows)]
fn update_shortcuts(choice: &str) {
    use std::os::windows::process::CommandExt;
    let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) else { return };
    let ico = dir.join("app-icons").join(format!("ecco-{choice}.ico"));
    if !ico.exists() {
        return;
    }
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $sm = [Environment]::GetFolderPath('Programs'); \
         $paths = @((Join-Path $sm 'Ecco\\Ecco.lnk'), (Join-Path $sm 'Ecco.lnk'), (Join-Path ([Environment]::GetFolderPath('Desktop')) 'Ecco.lnk')); \
         foreach ($p in $paths) {{ if (Test-Path -LiteralPath $p) {{ $s = $ws.CreateShortcut($p); $s.IconLocation = '{ico},0'; $s.Save() }} }}; \
         ie4uinit.exe -show",
        ico = ico.display().to_string().replace('\'', "''")
    );
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

#[cfg(not(windows))]
fn update_shortcuts(_choice: &str) {}
