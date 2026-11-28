mod appicon;
mod db;
mod eq;
mod i18n;
mod player;
mod lyrics;
mod media;
mod meta;
mod scanner;
mod stats;
mod tray;
mod updater;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use tauri::{AppHandle, Emitter, Manager, State};

use player::{Cmd, Player};

struct AppState {
    db: Mutex<Connection>,
    db_path: PathBuf,
    covers: PathBuf,
    scan: Arc<scanner::ScanState>,
    player: Mutex<Player>,
    media: media::Media,
}

type Res<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl AppState {
    fn with_db<T>(&self, f: impl FnOnce(&mut Connection) -> anyhow::Result<T>) -> Res<T> {
        let mut c = self.db.lock().map_err(err)?;
        f(&mut c).map_err(err)
    }
    fn scan(&self, app: AppHandle) {
        scanner::spawn(app, self.db_path.clone(), self.covers.clone(), self.scan.clone());
    }
    fn audio(&self, c: Cmd) {
        if let Ok(p) = self.player.lock() {
            p.send(c);
        }
    }
}

// ---------- Library ----------

#[tauri::command]
fn get_tracks(s: State<AppState>) -> Res<Vec<db::Track>> {
    s.with_db(|c| db::all_tracks(c))
}

#[tauri::command]
fn get_user_state(s: State<AppState>) -> Res<db::UserState> {
    s.with_db(|c| db::user_state(c))
}

#[tauri::command]
fn check_update(app: tauri::AppHandle) -> Option<updater::Update> {
    updater::check(&app)
}

#[tauri::command]
fn install_update(app: tauri::AppHandle, path: String) -> Result<(), String> {
    updater::install(&app, &path).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_app_icon() -> String {
    appicon::current()
}

#[tauri::command]
fn set_app_icon(app: tauri::AppHandle, choice: String) -> Result<(), String> {
    appicon::set(&app, &choice).map_err(|e| e.to_string())
}

#[tauri::command]
fn covers_dir(s: State<AppState>) -> String {
    s.covers.to_string_lossy().into_owned()
}

#[tauri::command]
fn list_folders(s: State<AppState>) -> Res<Vec<db::Folder>> {
    s.with_db(|c| db::folders(c))
}

#[tauri::command]
fn add_folders(app: AppHandle, s: State<AppState>, paths: Vec<String>) -> Res<()> {
    s.with_db(|c| {
        for p in &paths {
            db::add_folder(c, p)?;
        }
        Ok(())
    })?;
    s.scan(app);
    Ok(())
}

#[tauri::command]
fn remove_folder(app: AppHandle, s: State<AppState>, id: i64) -> Res<()> {
    s.with_db(|c| db::remove_folder(c, id))?;
    s.scan(app);
    Ok(())
}

#[tauri::command]
fn rescan(app: AppHandle, s: State<AppState>) {
    s.scan(app);
}

// ---------- Favorites, pins, history ----------

#[tauri::command]
fn toggle_favorite(s: State<AppState>, id: i64) -> Res<bool> {
    s.with_db(|c| db::toggle_favorite(c, id))
}

#[tauri::command]
fn toggle_track_pin(s: State<AppState>, id: i64) -> Res<bool> {
    s.with_db(|c| db::toggle_track_pin(c, id))
}

#[tauri::command]
fn record_play(s: State<AppState>, id: i64) -> Res<()> {
    s.with_db(|c| db::record_play(c, id))
}

// ---------- Metadata fixes (MusicBrainz) ----------

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(err)?.map_err(err)
}

#[tauri::command]
async fn mb_search(kind: String, title: String, artist: String, album: String, free: String) -> Res<Vec<meta::Candidate>> {
    blocking(move || {
        if kind == "release" {
            meta::search_releases(&album, &artist, &free)
        } else {
            meta::search_recordings(&title, &artist, &album, &free)
        }
    })
    .await
}

#[tauri::command]
async fn mb_release_tracks(release_id: String) -> Res<Vec<meta::ReleaseTrack>> {
    blocking(move || meta::release_tracks(&release_id)).await
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct FixItem {
    track_id: i64,
    #[serde(default)]
    fix: db::Fix,
}

/// Applies fixes (and the cover of the picked album, if any). Returns a warning message if something went wrong.
#[tauri::command]
async fn apply_fix(
    app: AppHandle,
    items: Vec<FixItem>,
    release_id: Option<String>,
    release_group_id: Option<String>,
    with_cover: bool,
) -> Res<Option<String>> {
    let covers = app.state::<AppState>().covers.clone();
    let (cover, warning) = match (&release_id, with_cover) {
        (Some(rid), true) => {
            let (rid, rgid) = (rid.clone(), release_group_id.clone());
            let res = blocking(move || {
                let bytes = meta::fetch_cover(&rid, rgid.as_deref())?;
                scanner::thumb_from_bytes(&covers, &format!("mb-{rid}"), &bytes)
                    .ok_or_else(|| anyhow::anyhow!(i18n::t("cover_unreadable", &[])))
            })
            .await;
            match res {
                Ok(k) => (Some(k), None),
                Err(e) => (None, Some(e)),
            }
        }
        _ => (None, None),
    };
    let s = app.state::<AppState>();
    s.with_db(|c| {
        for it in &items {
            db::save_fix(c, it.track_id, &it.fix, cover.as_deref(), release_id.as_deref())?;
        }
        db::apply_overrides(c)
    })?;
    let _ = app.emit("library://changed", ());
    Ok(warning)
}

#[tauri::command]
fn reset_fix(app: AppHandle, s: State<AppState>, track_ids: Vec<i64>) -> Res<()> {
    s.with_db(|c| {
        for id in &track_ids {
            db::reset_fix(c, *id)?;
        }
        Ok(())
    })?;
    s.scan(app);
    Ok(())
}

// ---------- Lyrics ----------

#[tauri::command]
async fn get_lyrics(app: AppHandle, track_id: i64, force: Option<bool>) -> Res<Option<lyrics::Lyrics>> {
    let force = force.unwrap_or(false);
    let q = {
        let s = app.state::<AppState>();
        if !force {
            if let Some(l) = s.with_db(|c| lyrics::cached(c, track_id))? {
                return Ok(Some(l));
            }
        }
        match s.with_db(|c| lyrics::query(c, track_id))? {
            Some(q) => q,
            None => return Ok(None),
        }
    };
    let l = blocking(move || Ok(match lyrics::local(&q) {
        Some(l) => l,
        None => lyrics::online(&q)?,
    }))
    .await?;
    app.state::<AppState>().with_db(|c| lyrics::store(c, track_id, &l))?;
    Ok(Some(l))
}

// ---------- Stats ----------

#[tauri::command]
fn log_listen(s: State<AppState>, listen_id: Option<i64>, track_id: i64, started_at: i64, seconds: f64) -> Res<i64> {
    s.with_db(|c| stats::log_listen(c, listen_id, track_id, started_at, seconds))
}

#[tauri::command]
fn get_stats(s: State<AppState>, period: String, force: Option<bool>) -> Res<stats::Stats> {
    s.with_db(|c| stats::get(c, &period, force.unwrap_or(false)))
}

// ---------- Playlists ----------

#[tauri::command]
fn get_playlists(s: State<AppState>) -> Res<Vec<db::Playlist>> {
    s.with_db(|c| db::playlists(c))
}

#[tauri::command]
fn create_playlist(s: State<AppState>, name: String, track_ids: Option<Vec<i64>>) -> Res<i64> {
    s.with_db(|c| {
        let id = db::create_playlist(c, name.trim())?;
        if let Some(t) = track_ids {
            db::set_playlist_tracks(c, id, &t)?;
        }
        Ok(id)
    })
}

/// Creates one playlist per picked folder, named after the folder, and adds the folder
/// to the library unless an indexed folder already covers it.
#[tauri::command]
fn import_folder_playlists(app: AppHandle, s: State<AppState>, paths: Vec<String>) -> Res<Vec<i64>> {
    let ids = s.with_db(|c| {
        let folders = db::folders(c)?;
        let mut ids = vec![];
        for p in &paths {
            let norm = |x: &str| x.trim_end_matches(['/', '\\']).to_lowercase();
            let covered = folders.iter().any(|f| {
                let (fp, pp) = (norm(&f.path), norm(p));
                pp == fp || pp.starts_with(&format!("{fp}\\")) || pp.starts_with(&format!("{fp}/"))
            });
            if !covered {
                db::add_folder(c, p)?;
            }
            let name = std::path::Path::new(p.trim_end_matches(['/', '\\']))
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Dossier")
                .to_string();
            ids.push(db::create_folder_playlist(c, &name, p.trim_end_matches(['/', '\\']))?);
        }
        Ok(ids)
    })?;
    s.scan(app);
    Ok(ids)
}

#[tauri::command]
fn rename_playlist(s: State<AppState>, id: i64, name: String) -> Res<()> {
    s.with_db(|c| db::rename_playlist(c, id, name.trim()))
}

#[tauri::command]
async fn set_playlist_cover(app: tauri::AppHandle, id: i64, path: Option<String>) -> Res<()> {
    let covers = app.state::<AppState>().covers.clone();
    let key = match path {
        Some(p) => {
            let key = format!("pl-{id}-{}", db::now());
            Some(
                tauri::async_runtime::spawn_blocking(move || scanner::square_thumb(&covers, &key, std::path::Path::new(&p)))
                    .await
                    .map_err(|e| e.to_string())?
                    .map_err(|e| i18n::t("image_unreadable", &[("e", &e.to_string())]))?,
            )
        }
        None => None,
    };
    let s = app.state::<AppState>();
    let old = s.with_db(|c| db::set_playlist_cover(c, id, key.as_deref()))?;
    if let Some(o) = old.filter(|o| o.starts_with("pl-")) {
        let _ = std::fs::remove_file(s.covers.join(format!("{o}.jpg")));
    }
    Ok(())
}

#[tauri::command]
fn delete_playlist(s: State<AppState>, id: i64) -> Res<()> {
    // The playlist's custom photo goes with it.
    let old = s.with_db(|c| db::set_playlist_cover(c, id, None))?;
    if let Some(o) = old.filter(|o| o.starts_with("pl-")) {
        let _ = std::fs::remove_file(s.covers.join(format!("{o}.jpg")));
    }
    s.with_db(|c| db::delete_playlist(c, id))
}

#[tauri::command]
fn set_playlist_tracks(s: State<AppState>, id: i64, track_ids: Vec<i64>) -> Res<()> {
    s.with_db(|c| db::set_playlist_tracks(c, id, &track_ids))
}

#[tauri::command]
fn toggle_playlist_pin(s: State<AppState>, id: i64) -> Res<bool> {
    s.with_db(|c| db::toggle_playlist_pin(c, id))
}

// ---------- Playback ----------

#[tauri::command]
fn player_load(s: State<AppState>, id: i64, autoplay: bool, start: Option<f64>, next: Option<i64>) -> Res<()> {
    let path = s
        .with_db(|c| db::track_path(c, id))?
        .ok_or_else(|| i18n::t("track_not_found", &[]))?;
    let next = next_track(&s, next);
    s.audio(Cmd::Load { path: path.into(), id, autoplay, start: start.unwrap_or(0.0), next });
    Ok(())
}

fn next_track(s: &AppState, id: Option<i64>) -> Option<(std::path::PathBuf, i64)> {
    let id = id?;
    let path = s.with_db(|c| db::track_path(c, id)).ok()??;
    Some((path.into(), id))
}

/// Tells the engine which track to chain after the current one, for gapless playback.
#[tauri::command]
fn player_set_next(s: State<AppState>, id: Option<i64>) {
    s.audio(Cmd::Next(next_track(&s, id)));
}

#[tauri::command]
fn player_eq(s: State<AppState>, settings: eq::EqSettings) {
    s.audio(Cmd::Eq(settings));
}

#[tauri::command]
fn player_play(s: State<AppState>) { s.audio(Cmd::Play) }
#[tauri::command]
fn player_pause(s: State<AppState>) { s.audio(Cmd::Pause) }
#[tauri::command]
fn player_toggle(s: State<AppState>) { s.audio(Cmd::Toggle) }
#[tauri::command]
fn player_seek(s: State<AppState>, position: f64) { s.audio(Cmd::Seek(position)) }
#[tauri::command]
fn player_volume(s: State<AppState>, volume: f32) { s.audio(Cmd::Volume(volume)) }
#[tauri::command]
fn player_stop(s: State<AppState>) { s.audio(Cmd::Stop) }

// ---------- Windows media overlay ----------

#[tauri::command]
fn media_track(s: State<AppState>, track: Option<media::NowPlaying>) {
    s.media.send(match track {
        Some(mut t) => {
            let cover = match t.cover.take() {
                Some(k) => s.covers.join(format!("{k}.jpg")),
                None => {
                    // No cover: show the Ecco logo rather than the previous track's cover.
                    let choice = appicon::current();
                    let p = s.covers.join(format!("ecco-{choice}.png"));
                    if !p.exists() {
                        let _ = std::fs::write(&p, appicon::png(&choice));
                    }
                    p
                }
            };
            t.cover = Some(cover.to_string_lossy().into_owned());
            media::Msg::Track(t)
        }
        None => media::Msg::Clear,
    });
}

#[tauri::command]
fn media_state(s: State<AppState>, playing: bool, position: f64) {
    s.media.send(media::Msg::State { playing, position });
}

/// The main webview reports the current track so the tray and taskbar buttons follow it.
#[tauri::command]
fn remote_state(app: AppHandle, title: Option<String>, artist: Option<String>, playing: bool) {
    tray::update(&app, title.as_deref(), artist.as_deref(), playing);
}

/// Interface language chosen in the webview: used for the tray menu, taskbar buttons and errors.
#[tauri::command]
fn set_language(app: AppHandle, lang: String) {
    if i18n::set(&lang) {
        tray::relabel(&app);
    }
}

/// Language picked in the installer (lang.txt next to the exe), if any.
#[tauri::command]
fn installer_language() -> Option<String> {
    i18n::installer_choice()
}

#[tauri::command]
fn show_main_window(app: AppHandle) {
    if let Some(w) = app.get_webview_window(tray::MINI) {
        let _ = w.hide();
    }
    tray::show_main(&app);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// The app used to be called Sonora. On Ecco's first launch, copy its data
/// (library, playlists, stats, fixes, covers, settings) to the new folder.
/// The old folder is left untouched.
fn migrate_from_sonora() {
    const OLD: &str = "app.sonora.player";
    const NEW: &str = "app.ecco.player";
    for var in ["APPDATA", "LOCALAPPDATA"] {
        let Some(base) = std::env::var_os(var).map(std::path::PathBuf::from) else { continue };
        let (old, new) = (base.join(OLD), base.join(NEW));
        if !old.is_dir() || new.exists() {
            continue;
        }
        let tmp = base.join(format!("{NEW}.migration"));
        let _ = std::fs::remove_dir_all(&tmp);
        if copy_dir(&old, &tmp).is_ok() {
            let _ = std::fs::rename(&tmp, &new);
        } else {
            let _ = std::fs::remove_dir_all(&tmp);
        }
    }
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let name = e.file_name();
        // The webview caches rebuild themselves.
        if matches!(name.to_str(), Some("Cache" | "Code Cache" | "GPUCache" | "ShaderCache" | "GrShaderCache" | "Crashpad")) {
            continue;
        }
        let ty = e.file_type()?;
        if ty.is_dir() {
            copy_dir(&e.path(), &to.join(&name))?;
        } else if ty.is_file() {
            std::fs::copy(e.path(), to.join(&name))?;
        }
    }
    Ok(())
}

pub fn run() {
    migrate_from_sonora();
    i18n::set(&i18n::installer_choice().unwrap_or_else(|| "en".into()));
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data = app.path().app_data_dir()?;
            let cache = app.path().app_cache_dir()?;
            std::fs::create_dir_all(&data)?;
            let covers = cache.join("covers");
            std::fs::create_dir_all(&covers)?;
            let db_path = data.join("library.db");
            let conn = db::open(&db_path)?;
            let has_folders = !db::folders(&conn)?.is_empty();
            let state = AppState {
                db: Mutex::new(conn),
                db_path,
                covers,
                scan: Arc::new(scanner::ScanState::default()),
                player: Mutex::new(player::spawn(app.handle().clone())),
                media: media::spawn(app.handle()),
            };
            appicon::apply_window(app.handle(), &appicon::current());
            if let Err(e) = tray::setup(app.handle(), appicon::image(&appicon::current())) {
                eprintln!("tray: {e}");
            }
            #[cfg(windows)]
            tray::thumbbar::install(app.handle());
            // Refresh the index in the background on startup.
            if has_folders {
                state.scan(app.handle().clone());
            }
            app.manage(state);
            Ok(())
        })
        .on_window_event(|win, e| {
            // The hidden mini player must not keep Ecco alive once the main window is closed.
            if win.label() == "main" && matches!(e, tauri::WindowEvent::Destroyed) {
                win.app_handle().exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![
            set_playlist_cover,
            check_update,
            install_update,
            get_app_icon,
            set_app_icon,
            get_tracks,
            get_user_state,
            covers_dir,
            list_folders,
            add_folders,
            remove_folder,
            rescan,
            toggle_favorite,
            toggle_track_pin,
            record_play,
            get_playlists,
            log_listen,
            get_lyrics,
            mb_search,
            mb_release_tracks,
            apply_fix,
            reset_fix,
            get_stats,
            create_playlist,
            import_folder_playlists,
            rename_playlist,
            delete_playlist,
            set_playlist_tracks,
            toggle_playlist_pin,
            player_load,
            player_play,
            player_pause,
            player_toggle,
            player_seek,
            player_volume,
            player_stop,
            player_set_next,
            player_eq,
            media_track,
            media_state,
            remote_state,
            show_main_window,
            set_language,
            installer_language,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement d'Ecco");
}

#[cfg(test)]
mod tests {
    #[test]
    fn migration_copies_data_without_caches() {
        let base = std::env::temp_dir().join(format!("ecco-mig-{}", std::process::id()));
        let old = base.join("app.sonora.player");
        std::fs::create_dir_all(old.join("covers")).unwrap();
        std::fs::create_dir_all(old.join("EBWebView/Default/Cache")).unwrap();
        std::fs::write(old.join("library.db"), b"db").unwrap();
        std::fs::write(old.join("covers/a.jpg"), b"img").unwrap();
        std::fs::write(old.join("EBWebView/Default/Cache/x"), b"c").unwrap();
        std::env::set_var("APPDATA", &base);
        std::env::set_var("LOCALAPPDATA", &base);
        super::migrate_from_sonora();
        let new = base.join("app.ecco.player");
        assert_eq!(std::fs::read(new.join("library.db")).unwrap(), b"db");
        assert!(new.join("covers/a.jpg").exists());
        assert!(!new.join("EBWebView/Default/Cache").exists());
        assert!(old.join("library.db").exists(), "l'ancien dossier reste intact");
        let _ = std::fs::remove_dir_all(&base);
    }
}
