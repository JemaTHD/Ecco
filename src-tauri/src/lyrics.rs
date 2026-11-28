//! Lyrics: .lrc file next to the track, then the file's tags, then LRCLIB (free synced lyrics).
//! The result (even "nothing found") is cached in SQLite.

use std::path::Path;
use std::time::Duration;

use anyhow::Result;
use lofty::file::TaggedFileExt;
use lofty::tag::ItemKey;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;

use crate::db::now;

const UA: &str = concat!("Ecco/", env!("CARGO_PKG_VERSION"), " ( local music player )");
/// If nothing was found online, try again after a week.
const RETRY_MISSING: i64 = 7 * 86400;

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Lyrics {
    pub synced: Option<String>,
    pub plain: Option<String>,
    pub instrumental: bool,
    pub source: String,
}

pub fn init(c: &Connection) -> Result<()> {
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS lyrics (
            track_id     INTEGER PRIMARY KEY REFERENCES tracks(id) ON DELETE CASCADE,
            synced       TEXT,
            plain        TEXT,
            instrumental INTEGER NOT NULL DEFAULT 0,
            source       TEXT NOT NULL,
            fetched_at   INTEGER NOT NULL
         );",
    )?;
    Ok(())
}

pub struct Query {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: f64,
}

pub fn query(c: &Connection, id: i64) -> Result<Option<Query>> {
    Ok(c
        .query_row(
            "SELECT path, title, artist, album, duration FROM tracks WHERE id = ?",
            [id],
            |r| Ok(Query { path: r.get(0)?, title: r.get(1)?, artist: r.get(2)?, album: r.get(3)?, duration: r.get(4)? }),
        )
        .optional()?)
}

pub fn cached(c: &Connection, id: i64) -> Result<Option<Lyrics>> {
    let row: Option<(Option<String>, Option<String>, bool, String, i64)> = c
        .query_row(
            "SELECT synced, plain, instrumental, source, fetched_at FROM lyrics WHERE track_id = ?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .optional()?;
    Ok(row.and_then(|(synced, plain, instrumental, source, at)| {
        let missing = synced.is_none() && plain.is_none() && !instrumental;
        (!missing || now() - at < RETRY_MISSING).then_some(Lyrics { synced, plain, instrumental, source })
    }))
}

pub fn store(c: &Connection, id: i64, l: &Lyrics) -> Result<()> {
    c.execute(
        "INSERT OR REPLACE INTO lyrics(track_id, synced, plain, instrumental, source, fetched_at) VALUES (?, ?, ?, ?, ?, ?)",
        params![id, l.synced, l.plain, l.instrumental, l.source, now()],
    )?;
    Ok(())
}

pub fn looks_synced(s: &str) -> bool {
    s.lines().filter(|l| is_timed(l.trim_start())).count() >= 3
}

fn is_timed(l: &str) -> bool {
    let b = l.as_bytes();
    b.len() > 6 && b[0] == b'[' && b[1].is_ascii_digit() && l[1..].find(':').map(|i| i <= 3).unwrap_or(false)
}

fn clean(s: String) -> Option<String> {
    let t = s.replace("\r\n", "\n").trim().to_string();
    (!t.is_empty()).then_some(t)
}

/// Looks locally first (no network).
pub fn local(q: &Query) -> Option<Lyrics> {
    let p = Path::new(&q.path);
    // 1. .lrc file with the same name
    if let Some(text) = std::fs::read(p.with_extension("lrc")).ok().map(|b| String::from_utf8_lossy(&b).into_owned()).and_then(clean) {
        return Some(if looks_synced(&text) {
            Lyrics { synced: Some(text), source: crate::i18n::t("lrc_file", &[]), ..Default::default() }
        } else {
            Lyrics { plain: Some(text), source: crate::i18n::t("lrc_file", &[]), ..Default::default() }
        });
    }
    // 2. Lyrics embedded in the tags
    let tf = lofty::read_from_path(p).ok()?;
    let text = tf.tags().iter().find_map(|t| t.get_string(&ItemKey::Lyrics).map(String::from)).and_then(clean)?;
    Some(if looks_synced(&text) {
        Lyrics { synced: Some(text), source: crate::i18n::t("file_tags", &[]), ..Default::default() }
    } else {
        Lyrics { plain: Some(text), source: crate::i18n::t("file_tags", &[]), ..Default::default() }
    })
}

fn from_lrclib(v: &Value) -> Lyrics {
    let get = |k: &str| v.get(k).and_then(Value::as_str).map(String::from).and_then(clean);
    Lyrics {
        synced: get("syncedLyrics"),
        plain: get("plainLyrics"),
        instrumental: v.get("instrumental").and_then(Value::as_bool).unwrap_or(false),
        source: "LRCLIB".into(),
    }
}

/// Picks the best search result: closest duration, synced if possible.
pub fn best_match(results: &[Value], duration: f64) -> Option<Lyrics> {
    results
        .iter()
        .filter(|v| {
            let d = v.get("duration").and_then(Value::as_f64).unwrap_or(0.0);
            duration <= 0.0 || d <= 0.0 || (d - duration).abs() <= 4.0
        })
        .min_by_key(|v| {
            let d = v.get("duration").and_then(Value::as_f64).unwrap_or(duration);
            let no_sync = v.get("syncedLyrics").and_then(Value::as_str).map(str::is_empty).unwrap_or(true);
            (no_sync, ((d - duration).abs() * 10.0) as i64)
        })
        .map(from_lrclib)
}

pub fn online(q: &Query) -> Result<Lyrics> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout(Duration::from_secs(15))
        .user_agent(UA)
        .build();
    let artist = if q.artist == "Artiste inconnu" { "" } else { q.artist.as_str() };
    // Exact match first (title, artist, album, duration)
    if !artist.is_empty() && q.duration > 0.0 {
        let dur = format!("{}", q.duration.round() as i64);
        match agent
            .get("https://lrclib.net/api/get")
            .query("track_name", &q.title)
            .query("artist_name", artist)
            .query("album_name", &q.album)
            .query("duration", &dur)
            .call()
        {
            Ok(r) => return Ok(from_lrclib(&r.into_json::<Value>()?)),
            Err(ureq::Error::Status(404, _)) => {}
            Err(e) => return Err(anyhow::anyhow!(crate::i18n::t("lrclib_down", &[("e", &e.to_string())]))),
        }
    }
    // Otherwise a broader search
    let mut req = agent.get("https://lrclib.net/api/search").query("track_name", &q.title);
    if !artist.is_empty() {
        req = req.query("artist_name", artist);
    }
    let res: Value = req.call().map_err(|e| anyhow::anyhow!(crate::i18n::t("lrclib_down", &[("e", &e.to_string())])))?.into_json()?;
    let list = res.as_array().cloned().unwrap_or_default();
    Ok(best_match(&list, q.duration).unwrap_or(Lyrics { source: "LRCLIB".into(), ..Default::default() }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn picks_lyrics() {
        assert!(looks_synced("[00:01.00] a\n[00:02.50] b\n[01:03.10] c"));
        assert!(!looks_synced("juste\ndes paroles\n[Refrain]\nsimples"));
        let res = vec![
            json!({"duration": 300.0, "syncedLyrics": "[00:01.00] mauvais", "plainLyrics": "x"}),
            json!({"duration": 188.0, "syncedLyrics": null, "plainLyrics": "texte"}),
            json!({"duration": 189.0, "syncedLyrics": "[00:01.00] bon", "plainLyrics": "texte"}),
        ];
        let l = best_match(&res, 188.4).unwrap();
        assert_eq!(l.synced.as_deref(), Some("[00:01.00] bon"));
        assert!(best_match(&res[..1], 188.0).is_none(), "durée trop différente");

        // .lrc file next to the track
        let dir = std::env::temp_dir().join(format!("ecco-lrc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("song.lrc"), "[00:01.00]Un\r\n[00:02.00]Deux\r\n[00:03.00]Trois\r\n").unwrap();
        let q = Query { path: dir.join("song.mp3").to_string_lossy().into(), title: "t".into(), artist: "a".into(), album: "b".into(), duration: 3.0 };
        let l = local(&q).unwrap();
        assert_eq!(l.source, "fichier .lrc");
        assert!(l.synced.unwrap().contains("[00:02.00]Deux"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
