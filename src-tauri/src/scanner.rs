//! Folder scan: reads tags with lofty, caches cover thumbnails on disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use anyhow::Result;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::PictureType;
use lofty::tag::{Accessor, ItemKey};
use rayon::prelude::*;
use rusqlite::params;
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use walkdir::WalkDir;

use crate::db;

pub const AUDIO_EXTS: &[&str] = &["mp3", "flac", "wav", "ogg", "oga", "m4a", "mp4", "aac", "aiff", "aif"];
const COVER_NAMES: &[&str] = &["cover", "folder", "front", "album", "albumart"];
const THUMB_SIZE: u32 = 320;

#[derive(Default)]
pub struct ScanState {
    running: AtomicBool,
    again: AtomicBool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    running: bool,
    done: usize,
    total: usize,
}

struct Meta {
    path: String,
    title: String,
    artist: String,
    album: String,
    album_artist: String,
    track_no: Option<u32>,
    disc_no: Option<u32>,
    year: Option<u32>,
    genre: Option<String>,
    duration: f64,
    cover: Option<String>,
    mtime: i64,
    size: i64,
    added_at: i64,
}

fn is_audio(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn secs(t: std::io::Result<std::time::SystemTime>) -> Option<i64> {
    t.ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs() as i64)
}

fn clean(s: Option<std::borrow::Cow<'_, str>>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Writes a JPEG thumbnail unless it already exists. Returns the cover key.
fn ensure_thumb(covers: &Path, key: &str, bytes: Option<&[u8]>, dir: &Path) -> Option<String> {
    let out = covers.join(format!("{key}.jpg"));
    if out.exists() {
        return Some(key.to_string());
    }
    let img = match bytes.and_then(|b| image::load_from_memory(b).ok()) {
        Some(i) => i,
        None => {
            // No embedded cover: look for cover.jpg, folder.png, etc.
            let found = std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
                let p = e.path();
                let stem = p.file_stem()?.to_str()?.to_ascii_lowercase();
                let ext = p.extension()?.to_str()?.to_ascii_lowercase();
                (COVER_NAMES.contains(&stem.as_str())
                    && matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp"))
                .then_some(p)
            })?;
            image::open(found).ok()?
        }
    };
    write_thumb(covers, key, &img)
}

/// Saves a JPEG thumbnail from an image (a downloaded cover, for example).
/// Playlist photo: centered square crop, 512 px.
pub fn square_thumb(covers: &Path, key: &str, src: &Path) -> anyhow::Result<String> {
    let img = image::ImageReader::open(src)?.with_guessed_format()?.decode()?;
    let side = img.width().min(img.height());
    let sq = img.crop_imm((img.width() - side) / 2, (img.height() - side) / 2, side, side);
    let out = sq.resize_exact(512.min(side).max(1), 512.min(side).max(1), image::imageops::FilterType::Lanczos3).to_rgb8();
    let path = covers.join(format!("{key}.jpg"));
    let mut f = std::io::BufWriter::new(std::fs::File::create(&path)?);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, 88).encode_image(&out)?;
    Ok(key.to_string())
}

pub fn thumb_from_bytes(covers: &Path, key: &str, bytes: &[u8]) -> Option<String> {
    let img = image::load_from_memory(bytes).ok()?;
    write_thumb(covers, key, &img)
}

fn write_thumb(covers: &Path, key: &str, img: &image::DynamicImage) -> Option<String> {
    let out = covers.join(format!("{key}.jpg"));
    let thumb = img.thumbnail(THUMB_SIZE, THUMB_SIZE).to_rgb8();
    // Unique temp name: several threads can handle the same album at once.
    static N: AtomicUsize = AtomicUsize::new(0);
    let tmp = covers.join(format!("{key}.{}.{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    let mut f = std::io::BufWriter::new(std::fs::File::create(&tmp).ok()?);
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, 85)
        .encode_image(&thumb)
        .ok()?;
    drop(f);
    if std::fs::rename(&tmp, &out).is_err() {
        let _ = std::fs::remove_file(&tmp);
        if !out.exists() {
            return None;
        }
    }
    Some(key.to_string())
}

fn read_meta(path: &Path, covers: &Path, mtime: i64, size: i64, added_at: i64) -> Meta {
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Sans titre").to_string();
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut m = Meta {
        path: path.to_string_lossy().into_owned(),
        title: stem,
        artist: "Artiste inconnu".into(),
        album: "Album inconnu".into(),
        album_artist: String::new(),
        track_no: None,
        disc_no: None,
        year: None,
        genre: None,
        duration: 0.0,
        cover: None,
        mtime,
        size,
        added_at,
    };
    let mut picture: Option<Vec<u8>> = None;
    if let Ok(tf) = lofty::read_from_path(path) {
        m.duration = tf.properties().duration().as_secs_f64();
        if let Some(tag) = tf.primary_tag().or_else(|| tf.first_tag()) {
            if let Some(v) = clean(tag.title()) { m.title = v; }
            if let Some(v) = clean(tag.artist()) { m.artist = v; }
            if let Some(v) = clean(tag.album()) { m.album = v; }
            if let Some(v) = tag.get_string(&ItemKey::AlbumArtist).map(|s| s.trim()).filter(|s| !s.is_empty()) {
                m.album_artist = v.to_string();
            }
            m.track_no = tag.track();
            m.disc_no = tag.disk();
            m.year = tag.year();
            m.genre = clean(tag.genre());
            let pics = tag.pictures();
            picture = pics
                .iter()
                .find(|p| p.pic_type() == PictureType::CoverFront)
                .or_else(|| pics.first())
                .map(|p| p.data().to_vec());
        }
    }
    if m.album_artist.is_empty() {
        m.album_artist = m.artist.clone();
    }
    // No album tag: group by folder and use its name.
    let tagged_album = m.album != "Album inconnu";
    if !tagged_album {
        if let Some(name) = dir.file_name().and_then(|n| n.to_str()) {
            m.album = name.to_string();
        }
    }
    let key_src = if tagged_album {
        format!("{}\0{}", m.album_artist.to_lowercase(), m.album.to_lowercase())
    } else {
        dir.to_string_lossy().to_lowercase()
    };
    let key = blake3::hash(key_src.as_bytes()).to_hex()[..20].to_string();
    m.cover = ensure_thumb(covers, &key, picture.as_deref(), dir);
    m
}

/// Starts a background scan. If one is already running, it runs again once it's done.
pub fn spawn(app: AppHandle, db_path: PathBuf, covers: PathBuf, state: Arc<ScanState>) {
    if state.running.swap(true, Ordering::SeqCst) {
        state.again.store(true, Ordering::SeqCst);
        return;
    }
    std::thread::spawn(move || {
        loop {
            state.again.store(false, Ordering::SeqCst);
            if let Err(e) = run(&app, &db_path, &covers) {
                eprintln!("scan: {e:#}");
            }
            if !state.again.load(Ordering::SeqCst) {
                break;
            }
        }
        state.running.store(false, Ordering::SeqCst);
        let _ = app.emit("library://scan", Progress { running: false, done: 0, total: 0 });
        let _ = app.emit("library://changed", ());
    });
}

fn run(app: &AppHandle, db_path: &Path, covers: &Path) -> Result<()> {
    std::fs::create_dir_all(covers)?;
    let mut conn = db::open(db_path)?;
    let folders = db::folders(&conn)?;

    // Already indexed files: path -> (mtime, size)
    let mut known: HashMap<String, (i64, i64)> = HashMap::new();
    {
        let mut st = conn.prepare("SELECT path, mtime, size FROM tracks")?;
        for r in st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))? {
            let (p, m, s): (String, i64, i64) = r?;
            known.insert(p, (m, s));
        }
    }

    // 1. List the files
    let mut todo: Vec<(i64, PathBuf, i64, i64, i64)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for f in &folders {
        for e in WalkDir::new(&f.path).follow_links(true).into_iter().flatten() {
            if !e.file_type().is_file() || !is_audio(e.path()) {
                continue;
            }
            let Ok(md) = e.metadata() else { continue };
            let mtime = secs(md.modified()).unwrap_or(0);
            let size = md.len() as i64;
            let p = e.path().to_string_lossy().into_owned();
            let unchanged = known.get(&p).map(|&(m, s)| m == mtime && s == size).unwrap_or(false);
            seen.push(p);
            if !unchanged {
                let added = secs(md.created()).unwrap_or(mtime);
                todo.push((f.id, e.into_path(), mtime, size, added));
            }
        }
    }

    // 2. Drop files that are gone
    {
        let seen: std::collections::HashSet<&str> = seen.iter().map(String::as_str).collect();
        let gone: Vec<&String> = known.keys().filter(|k| !seen.contains(k.as_str())).collect();
        if !gone.is_empty() {
            let tx = conn.transaction()?;
            {
                let mut st = tx.prepare("DELETE FROM tracks WHERE path = ?")?;
                for p in gone {
                    st.execute([p])?;
                }
            }
            tx.commit()?;
        }
    }

    // 3. Read tags in parallel, write in batches
    let total = todo.len();
    let done = AtomicUsize::new(0);
    let _ = app.emit("library://scan", Progress { running: true, done: 0, total });
    for chunk in todo.chunks(256) {
        let metas: Vec<(i64, Meta)> = chunk
            .par_iter()
            .map(|(fid, p, m, s, a)| (*fid, read_meta(p, covers, *m, *s, *a)))
            .collect();
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO tracks(folder_id, path, title, artist, album, album_artist, track_no,
                    disc_no, year, genre, duration, cover, mtime, size, added_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
                 ON CONFLICT(path) DO UPDATE SET
                    folder_id=excluded.folder_id, title=excluded.title, artist=excluded.artist,
                    album=excluded.album, album_artist=excluded.album_artist,
                    track_no=excluded.track_no, disc_no=excluded.disc_no, year=excluded.year,
                    genre=excluded.genre, duration=excluded.duration, cover=excluded.cover,
                    mtime=excluded.mtime, size=excluded.size",
            )?;
            for (fid, m) in &metas {
                st.execute(params![
                    fid, m.path, m.title, m.artist, m.album, m.album_artist, m.track_no,
                    m.disc_no, m.year, m.genre, m.duration, m.cover, m.mtime, m.size, m.added_at
                ])?;
            }
        }
        tx.commit()?;
        let d = done.fetch_add(metas.len(), Ordering::SeqCst) + metas.len();
        let _ = app.emit("library://scan", Progress { running: true, done: d, total });
    }
    db::apply_overrides(&conn)?;
    db::sync_folder_playlists(&mut conn)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::Source;

    /// Run with ECCO_FIXTURES=<folder containing music/> cargo test
    #[test]
    fn reads_tags_covers_and_decodes() {
        let Ok(root) = std::env::var("ECCO_FIXTURES") else { return };
        let root = PathBuf::from(root);
        let covers = root.join("covers-test");
        std::fs::create_dir_all(&covers).unwrap();
        for ext in ["mp3", "flac", "m4a", "ogg", "wav"] {
            let p = root.join(format!("music/Artist/Album/track.{ext}"));
            let m = read_meta(&p, &covers, 0, 0, 0);
            println!("{ext}: title={} artist={} album={} track={:?} year={:?} dur={:.2} cover={:?}",
                m.title, m.artist, m.album, m.track_no, m.year, m.duration, m.cover);
            assert!(m.duration > 11.0, "{ext} durée");
            assert!(m.cover.is_some(), "{ext} pochette");
            if ext != "wav" {
                assert_eq!(m.title, "Titre", "{ext} titre");
                assert_eq!(m.album_artist, "Artiste Test", "{ext} artiste d'album");
            }
            let f = std::fs::File::open(&p).unwrap();
            let mut d = rodio::Decoder::try_from(f).expect(ext);
            d.try_seek(std::time::Duration::from_secs(5)).expect("seek");
            assert!(d.by_ref().take(44100).count() > 1000, "{ext} décodage");
        }
        let p = root.join("music/NoTags/morceau sans tag.mp3");
        let m = read_meta(&p, &covers, 0, 0, 0);
        assert_eq!(m.title, "morceau sans tag");
        assert_eq!(m.artist, "Artiste inconnu");
        assert_eq!(m.album, "NoTags");
        assert!(m.cover.is_some(), "pochette du dossier");
        let thumb = image::open(covers.join(format!("{}.jpg", m.cover.unwrap()))).unwrap();
        assert!(thumb.width() <= THUMB_SIZE);
    }
}

#[cfg(test)]
mod cover_tests {
    #[test]
    fn playlist_photo_is_cropped_square() {
        let dir = std::env::temp_dir().join(format!("ecco-plcover-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("photo.png");
        image::RgbImage::from_pixel(900, 600, image::Rgb([200, 40, 90])).save(&src).unwrap();
        let key = super::square_thumb(&dir, "pl-1-1", &src).unwrap();
        let out = image::open(dir.join(format!("{key}.jpg"))).unwrap();
        assert_eq!((out.width(), out.height()), (512, 512));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
