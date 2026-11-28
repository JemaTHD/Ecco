//! Updates without reinstalling by hand: Ecco looks in the folder where new builds land
//! (Documents\claude\Mediaplayer) and runs the newest installer silently. It keeps the
//! install folder and the chosen icon, then restarts the app.

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Manager};

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub version: String,
    pub path: String,
    /// Already tried once (if the install failed, don't keep retrying).
    pub attempted: bool,
}

type Ver = (u32, u32, u32);

pub fn parse_version(s: &str) -> Option<Ver> {
    let mut it = s.split('.').map(|p| p.parse::<u32>().ok());
    let v = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(v)
}

/// `Ecco_1.2.3_x64-setup.exe` → (1, 2, 3)
pub fn installer_version(name: &str) -> Option<Ver> {
    parse_version(name.strip_prefix("Ecco_")?.strip_suffix("_x64-setup.exe")?)
}

pub fn dirs(app: &AppHandle) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(d) = app.path().document_dir() {
        out.push(d.join("claude").join("Mediaplayer"));
    }
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let d = PathBuf::from(home).join("Documents").join("claude").join("Mediaplayer");
        if !out.contains(&d) {
            out.push(d);
        }
    }
    out
}

/// Newest installer, strictly newer than `current`.
pub fn newest(dirs: &[PathBuf], current: Ver) -> Option<(Ver, PathBuf)> {
    dirs.iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            installer_version(&name).map(|v| (v, e.path()))
        })
        .filter(|(v, p)| *v > current && p.is_file())
        .max_by_key(|(v, _)| *v)
}

fn attempt_file(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_data_dir().ok()?.join("update-attempt.txt"))
}

fn current(app: &AppHandle) -> Ver {
    let v = app.package_info().version.clone();
    (v.major as u32, v.minor as u32, v.patch as u32)
}

pub fn check(app: &AppHandle) -> Option<Update> {
    let (v, path) = newest(&dirs(app), current(app))?;
    let version = format!("{}.{}.{}", v.0, v.1, v.2);
    let attempted = attempt_file(app)
        .and_then(|f| std::fs::read_to_string(f).ok())
        .is_some_and(|s| s.trim() == version);
    Some(Update { version, path: path.to_string_lossy().into_owned(), attempted })
}

pub fn install(app: &AppHandle, path: &str) -> anyhow::Result<()> {
    // Only ever run a newer Ecco installer from the updates folder.
    let p = Path::new(path);
    let ok_dir = p.parent().is_some_and(|d| dirs(app).iter().any(|x| x == d));
    let ver = p.file_name().and_then(|n| installer_version(&n.to_string_lossy()));
    let Some(v) = ver.filter(|v| ok_dir && *v > current(app)) else {
        anyhow::bail!("installeur refusé : {path}");
    };
    if let Some(f) = attempt_file(app) {
        let _ = std::fs::write(f, format!("{}.{}.{}", v.0, v.1, v.2));
    }
    // /P: no prompts, /UPDATE: keep the shortcuts, /R: restart Ecco when done.
    std::process::Command::new(p).args(["/P", "/UPDATE", "/R"]).spawn()?;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        app.exit(0);
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_newest_installer() {
        assert_eq!(installer_version("Ecco_0.2.10_x64-setup.exe"), Some((0, 2, 10)));
        assert_eq!(installer_version("Sonora_0.1.7_x64-setup.exe"), None);
        assert_eq!(installer_version("Ecco_0.2_x64-setup.exe"), None);
        let dir = std::env::temp_dir().join(format!("ecco-upd-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for n in ["Ecco_0.2.1_x64-setup.exe", "Ecco_0.2.10_x64-setup.exe", "Ecco_0.2.9_x64-setup.exe", "notes.txt"] {
            std::fs::write(dir.join(n), b"x").unwrap();
        }
        let (v, p) = newest(&[dir.clone()], (0, 2, 3)).unwrap();
        assert_eq!(v, (0, 2, 10));
        assert!(p.ends_with("Ecco_0.2.10_x64-setup.exe"));
        assert!(newest(&[dir.clone()], (0, 2, 10)).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
