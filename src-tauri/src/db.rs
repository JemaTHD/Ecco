//! SQLite index: tracks, folders, playlists, favorites, pins, history.

use std::path::Path;

use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

const SCHEMA: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS folders (
    id    INTEGER PRIMARY KEY,
    path  TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS tracks (
    id           INTEGER PRIMARY KEY,
    folder_id    INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
    path         TEXT NOT NULL UNIQUE,
    title        TEXT NOT NULL,
    artist       TEXT NOT NULL,
    album        TEXT NOT NULL,
    album_artist TEXT NOT NULL,
    track_no     INTEGER,
    disc_no      INTEGER,
    year         INTEGER,
    genre        TEXT,
    duration     REAL NOT NULL DEFAULT 0,
    cover        TEXT,
    mtime        INTEGER NOT NULL,
    size         INTEGER NOT NULL,
    added_at     INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_tracks_album ON tracks(album_artist, album, disc_no, track_no);
CREATE INDEX IF NOT EXISTS idx_tracks_folder ON tracks(folder_id);

CREATE TABLE IF NOT EXISTS playlists (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    pinned_at  INTEGER
);

CREATE TABLE IF NOT EXISTS playlist_tracks (
    playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    track_id    INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    position    INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_pt ON playlist_tracks(playlist_id, position);

CREATE TABLE IF NOT EXISTS favorites (
    track_id INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
    added_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS pinned_tracks (
    track_id  INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
    pinned_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS plays (
    track_id  INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    played_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_plays ON plays(played_at DESC);
"#;

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn open(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(SCHEMA)?;
    // Migration: folder-backed playlists (no-op if the columns already exist).
    let _ = conn.execute("ALTER TABLE playlists ADD COLUMN source_dir TEXT", []);
    let _ = conn.execute("ALTER TABLE playlists ADD COLUMN source_max_id INTEGER NOT NULL DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE playlists ADD COLUMN cover TEXT", []);
    crate::stats::init(&conn)?;
    crate::lyrics::init(&conn)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS track_overrides (
            track_id     INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
            title        TEXT,
            artist       TEXT,
            album        TEXT,
            album_artist TEXT,
            year         INTEGER,
            cover        TEXT,
            release_id   TEXT,
            updated_at   INTEGER NOT NULL
         );",
    )?;
    Ok(conn)
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub track_no: Option<u32>,
    pub disc_no: Option<u32>,
    pub year: Option<u32>,
    pub genre: Option<String>,
    pub duration: f64,
    pub cover: Option<String>,
    pub added_at: i64,
    pub fixed: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: i64,
    pub path: String,
    pub track_count: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub created_at: i64,
    pub pinned: bool,
    pub source_dir: Option<String>,
    /// User-picked photo (thumbnail in the covers folder), otherwise the auto mosaic.
    pub cover: Option<String>,
    pub track_ids: Vec<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserState {
    pub favorites: Vec<i64>,
    pub pinned_tracks: Vec<i64>,
    pub recent: Vec<i64>,
}

pub fn all_tracks(c: &Connection) -> Result<Vec<Track>> {
    let mut st = c.prepare(
        "SELECT id, title, artist, album, album_artist, track_no, disc_no, year, genre,
                duration, cover, added_at,
                EXISTS(SELECT 1 FROM track_overrides o WHERE o.track_id = tracks.id)
         FROM tracks
         ORDER BY album_artist COLLATE NOCASE, album COLLATE NOCASE, disc_no, track_no, title",
    )?;
    let rows = st.query_map([], |r| {
        Ok(Track {
            id: r.get(0)?,
            title: r.get(1)?,
            artist: r.get(2)?,
            album: r.get(3)?,
            album_artist: r.get(4)?,
            track_no: r.get(5)?,
            disc_no: r.get(6)?,
            year: r.get(7)?,
            genre: r.get(8)?,
            duration: r.get(9)?,
            cover: r.get(10)?,
            added_at: r.get(11)?,
            fixed: r.get(12)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Metadata fix typed in or picked by the user. Empty fields are left alone.
#[derive(serde::Deserialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Fix {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub year: Option<u32>,
}

fn nonempty(s: &Option<String>) -> Option<String> {
    s.as_ref().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

pub fn save_fix(c: &mut Connection, track_id: i64, f: &Fix, cover: Option<&str>, release_id: Option<&str>) -> Result<()> {
    c.execute(
        "INSERT INTO track_overrides(track_id, title, artist, album, album_artist, year, cover, release_id, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(track_id) DO UPDATE SET
            title = COALESCE(excluded.title, title),
            artist = COALESCE(excluded.artist, artist),
            album = COALESCE(excluded.album, album),
            album_artist = COALESCE(excluded.album_artist, album_artist),
            year = COALESCE(excluded.year, year),
            cover = COALESCE(excluded.cover, cover),
            release_id = COALESCE(excluded.release_id, release_id),
            updated_at = excluded.updated_at",
        params![
            track_id, nonempty(&f.title), nonempty(&f.artist), nonempty(&f.album),
            nonempty(&f.album_artist), f.year, cover, release_id, now()
        ],
    )?;
    // Title or artist changed, so look the lyrics up again.
    c.execute("DELETE FROM lyrics WHERE track_id = ?", [track_id])?;
    Ok(())
}

/// Copies the fixes into the tracks table (after every scan and every fix).
pub fn apply_overrides(c: &Connection) -> Result<()> {
    c.execute(
        "UPDATE tracks SET
            title = COALESCE(o.title, tracks.title),
            artist = COALESCE(o.artist, tracks.artist),
            album = COALESCE(o.album, tracks.album),
            album_artist = COALESCE(o.album_artist, tracks.album_artist),
            year = COALESCE(o.year, tracks.year),
            cover = COALESCE(o.cover, tracks.cover)
         FROM track_overrides o WHERE o.track_id = tracks.id",
        [],
    )?;
    Ok(())
}

/// Drops the fixes and forces the files to be re-read on the next scan.
pub fn reset_fix(c: &Connection, track_id: i64) -> Result<()> {
    c.execute("DELETE FROM track_overrides WHERE track_id = ?", [track_id])?;
    c.execute("UPDATE tracks SET mtime = -1 WHERE id = ?", [track_id])?;
    Ok(())
}

pub fn track_path(c: &Connection, id: i64) -> Result<Option<String>> {
    Ok(c
        .query_row("SELECT path FROM tracks WHERE id = ?", [id], |r| r.get(0))
        .optional()?)
}

pub fn folders(c: &Connection) -> Result<Vec<Folder>> {
    let mut st = c.prepare(
        "SELECT f.id, f.path, (SELECT COUNT(*) FROM tracks t WHERE t.folder_id = f.id)
         FROM folders f ORDER BY f.path",
    )?;
    let rows = st.query_map([], |r| {
        Ok(Folder { id: r.get(0)?, path: r.get(1)?, track_count: r.get(2)? })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn add_folder(c: &Connection, path: &str) -> Result<i64> {
    c.execute("INSERT OR IGNORE INTO folders(path) VALUES (?)", [path])?;
    Ok(c.query_row("SELECT id FROM folders WHERE path = ?", [path], |r| r.get(0))?)
}

pub fn remove_folder(c: &Connection, id: i64) -> Result<()> {
    c.execute("DELETE FROM folders WHERE id = ?", [id])?;
    Ok(())
}

pub fn playlists(c: &Connection) -> Result<Vec<Playlist>> {
    let mut st = c.prepare(
        "SELECT id, name, created_at, pinned_at IS NOT NULL, source_dir, cover FROM playlists
         ORDER BY pinned_at IS NULL, pinned_at, name COLLATE NOCASE",
    )?;
    let mut lists: Vec<Playlist> = st
        .query_map([], |r| {
            Ok(Playlist {
                id: r.get(0)?,
                name: r.get(1)?,
                created_at: r.get(2)?,
                pinned: r.get(3)?,
                source_dir: r.get(4)?,
                cover: r.get(5)?,
                track_ids: vec![],
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut tst =
        c.prepare("SELECT track_id FROM playlist_tracks WHERE playlist_id = ? ORDER BY position")?;
    for p in &mut lists {
        p.track_ids = tst
            .query_map([p.id], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(lists)
}

pub fn create_playlist(c: &Connection, name: &str) -> Result<i64> {
    c.execute("INSERT INTO playlists(name, created_at) VALUES (?, ?)", params![name, now()])?;
    Ok(c.last_insert_rowid())
}

/// Creates a playlist backed by a folder. Tracks get added by `sync_folder_playlists`.
pub fn create_folder_playlist(c: &Connection, name: &str, dir: &str) -> Result<i64> {
    c.execute(
        "INSERT INTO playlists(name, created_at, source_dir, source_max_id) VALUES (?, ?, ?, 0)",
        params![name, now(), dir],
    )?;
    Ok(c.last_insert_rowid())
}

fn with_sep(dir: &str) -> String {
    let sep = if dir.contains('\\') { '\\' } else { '/' };
    if dir.ends_with(sep) { dir.to_string() } else { format!("{dir}{sep}") }
}

/// Adds tracks that showed up since the last sync to folder-backed playlists.
/// A track removed from the playlist by hand doesn't come back.
pub fn sync_folder_playlists(c: &mut Connection) -> Result<()> {
    let lists: Vec<(i64, String, i64)> = {
        let mut st = c.prepare("SELECT id, source_dir, source_max_id FROM playlists WHERE source_dir IS NOT NULL")?;
        let v = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        v
    };
    let tx = c.transaction()?;
    for (id, dir, max_id) in lists {
        let prefix = with_sep(&dir);
        let new_ids: Vec<i64> = {
            let mut st = tx.prepare(
                "SELECT id FROM tracks WHERE id > ?1 AND substr(path, 1, length(?2)) = ?2
                   AND id NOT IN (SELECT track_id FROM playlist_tracks WHERE playlist_id = ?3)
                 ORDER BY path COLLATE NOCASE",
            )?;
            let v = st.query_map(params![max_id, prefix, id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            v
        };
        let top: i64 = tx.query_row("SELECT COALESCE(MAX(id), 0) FROM tracks", [], |r| r.get(0))?;
        let start: i64 = tx.query_row(
            "SELECT COALESCE(MAX(position) + 1, 0) FROM playlist_tracks WHERE playlist_id = ?",
            [id],
            |r| r.get(0),
        )?;
        for (i, t) in new_ids.iter().enumerate() {
            tx.execute(
                "INSERT INTO playlist_tracks(playlist_id, track_id, position) VALUES (?, ?, ?)",
                params![id, t, start + i as i64],
            )?;
        }
        tx.execute("UPDATE playlists SET source_max_id = ? WHERE id = ?", params![top, id])?;
    }
    tx.commit()?;
    Ok(())
}

pub fn rename_playlist(c: &Connection, id: i64, name: &str) -> Result<()> {
    c.execute("UPDATE playlists SET name = ? WHERE id = ?", params![name, id])?;
    Ok(())
}

/// Sets a playlist's photo; returns the old key so its file can be deleted.
pub fn set_playlist_cover(c: &Connection, id: i64, cover: Option<&str>) -> Result<Option<String>> {
    let old: Option<String> = c.query_row("SELECT cover FROM playlists WHERE id = ?", [id], |r| r.get(0))?;
    c.execute("UPDATE playlists SET cover = ? WHERE id = ?", params![cover, id])?;
    Ok(old)
}

pub fn delete_playlist(c: &Connection, id: i64) -> Result<()> {
    c.execute("DELETE FROM playlists WHERE id = ?", [id])?;
    Ok(())
}

/// Replaces the whole content of a playlist (add, remove, reorder).
pub fn set_playlist_tracks(c: &mut Connection, id: i64, track_ids: &[i64]) -> Result<()> {
    let tx = c.transaction()?;
    tx.execute("DELETE FROM playlist_tracks WHERE playlist_id = ?", [id])?;
    {
        let mut st = tx.prepare(
            "INSERT INTO playlist_tracks(playlist_id, track_id, position) VALUES (?, ?, ?)",
        )?;
        for (i, t) in track_ids.iter().enumerate() {
            st.execute(params![id, t, i as i64])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn toggle_playlist_pin(c: &Connection, id: i64) -> Result<bool> {
    let pinned: bool = c.query_row(
        "SELECT pinned_at IS NOT NULL FROM playlists WHERE id = ?",
        [id],
        |r| r.get(0),
    )?;
    if pinned {
        c.execute("UPDATE playlists SET pinned_at = NULL WHERE id = ?", [id])?;
    } else {
        c.execute("UPDATE playlists SET pinned_at = ? WHERE id = ?", params![now(), id])?;
    }
    Ok(!pinned)
}

fn toggle_in(c: &Connection, table: &str, col: &str, id: i64) -> Result<bool> {
    let removed = c.execute(&format!("DELETE FROM {table} WHERE track_id = ?"), [id])?;
    if removed > 0 {
        return Ok(false);
    }
    c.execute(
        &format!("INSERT INTO {table}(track_id, {col}) VALUES (?, ?)"),
        params![id, now()],
    )?;
    Ok(true)
}

pub fn toggle_favorite(c: &Connection, id: i64) -> Result<bool> {
    toggle_in(c, "favorites", "added_at", id)
}

pub fn toggle_track_pin(c: &Connection, id: i64) -> Result<bool> {
    toggle_in(c, "pinned_tracks", "pinned_at", id)
}

pub fn record_play(c: &Connection, id: i64) -> Result<()> {
    c.execute("INSERT INTO plays(track_id, played_at) VALUES (?, ?)", params![id, now()])?;
    // Keep the history short so the database stays small.
    c.execute(
        "DELETE FROM plays WHERE rowid NOT IN (SELECT rowid FROM plays ORDER BY played_at DESC LIMIT 500)",
        [],
    )?;
    Ok(())
}

pub fn user_state(c: &Connection) -> Result<UserState> {
    let ids = |sql: &str| -> Result<Vec<i64>> {
        let mut st = c.prepare(sql)?;
        let v = st.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        Ok(v)
    };
    Ok(UserState {
        favorites: ids("SELECT track_id FROM favorites ORDER BY added_at DESC")?,
        pinned_tracks: ids("SELECT track_id FROM pinned_tracks ORDER BY pinned_at")?,
        recent: ids(
            "SELECT track_id FROM plays GROUP BY track_id ORDER BY MAX(played_at) DESC LIMIT 50",
        )?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playlists_favorites_pins() {
        let dir = std::env::temp_dir().join(format!("ecco-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut c = open(&dir.join("t.db")).unwrap();
        let f = add_folder(&c, "/music").unwrap();
        for i in 1..=3 {
            c.execute(
                "INSERT INTO tracks(folder_id,path,title,artist,album,album_artist,mtime,size,added_at) VALUES (?,?,?,?,?,?,0,0,0)",
                params![f, format!("/music/{i}.mp3"), format!("T{i}"), "A", "B", "A"],
            ).unwrap();
        }
        assert_eq!(all_tracks(&c).unwrap().len(), 3);
        assert!(toggle_favorite(&c, 2).unwrap());
        assert!(toggle_track_pin(&c, 3).unwrap());
        let p = create_playlist(&c, "Mix").unwrap();
        set_playlist_tracks(&mut c, p, &[3, 1]).unwrap();
        assert!(toggle_playlist_pin(&c, p).unwrap());
        record_play(&c, 1).unwrap();
        let u = user_state(&c).unwrap();
        assert_eq!((u.favorites, u.pinned_tracks, u.recent), (vec![2], vec![3], vec![1]));
        let pl = playlists(&c).unwrap();
        assert_eq!(pl[0].track_ids, vec![3, 1]);
        assert!(pl[0].pinned);
        assert!(!toggle_favorite(&c, 2).unwrap());
        // Folder-backed playlist
        let fp = create_folder_playlist(&c, "music", "/music").unwrap();
        sync_folder_playlists(&mut c).unwrap();
        let get = |c: &Connection| playlists(c).unwrap().into_iter().find(|p| p.id == fp).unwrap();
        assert_eq!(get(&c).track_ids, vec![1, 2, 3]);
        assert_eq!(get(&c).source_dir.as_deref(), Some("/music"));
        set_playlist_tracks(&mut c, fp, &[1, 3]).unwrap();
        c.execute("INSERT INTO tracks(folder_id,path,title,artist,album,album_artist,mtime,size,added_at) VALUES (?,'/music/4.mp3','T4','A','B','A',0,0,0)", [f]).unwrap();
        c.execute("INSERT INTO tracks(folder_id,path,title,artist,album,album_artist,mtime,size,added_at) VALUES (?,'/musicx/5.mp3','T5','A','B','A',0,0,0)", [f]).unwrap();
        sync_folder_playlists(&mut c).unwrap();
        assert_eq!(get(&c).track_ids, vec![1, 3, 4], "le retiré ne revient pas, le nouveau arrive, l'autre dossier est ignoré");
        // Fixes: applied, merged, then reverted
        save_fix(&mut c, 1, &Fix { artist: Some("Bon Artiste".into()), ..Default::default() }, Some("mb-x"), Some("rel")).unwrap();
        save_fix(&mut c, 1, &Fix { album: Some("Bon Album".into()), artist: Some("  ".into()), ..Default::default() }, None, None).unwrap();
        apply_overrides(&c).unwrap();
        let t1 = all_tracks(&c).unwrap().into_iter().find(|t| t.id == 1).unwrap();
        assert_eq!((t1.artist.as_str(), t1.album.as_str(), t1.cover.as_deref(), t1.fixed), ("Bon Artiste", "Bon Album", Some("mb-x"), true));
        reset_fix(&c, 1).unwrap();
        assert!(!all_tracks(&c).unwrap().into_iter().find(|t| t.id == 1).unwrap().fixed);
        // Removing the folder deletes its tracks and cascades to references
        remove_folder(&c, f).unwrap();
        assert!(all_tracks(&c).unwrap().is_empty());
        assert!(playlists(&c).unwrap()[0].track_ids.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
