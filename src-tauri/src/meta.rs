//! Track matching through MusicBrainz and covers from the Cover Art Archive (same idea as Lidarr).
//! MusicBrainz allows one request per second, so every request goes through a shared lock.

use std::io::Read;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use serde::Serialize;
use serde_json::Value;

const UA: &str = concat!("Ecco/", env!("CARGO_PKG_VERSION"), " ( local music player )");
const MB: &str = "https://musicbrainz.org/ws/2";
static LAST: Mutex<Option<Instant>> = Mutex::new(None);

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout(Duration::from_secs(20))
        .user_agent(UA)
        .build()
}

/// Stays under one request per second (with a small margin).
fn throttle() {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(t) = *last {
        let wait = Duration::from_millis(1100).saturating_sub(t.elapsed());
        std::thread::sleep(wait);
    }
    *last = Some(Instant::now());
}

fn mb_get(path: &str, query: &[(&str, &str)]) -> Result<Value> {
    for attempt in 0..3 {
        throttle();
        let mut req = agent().get(&format!("{MB}/{path}")).query("fmt", "json");
        for (k, v) in query {
            req = req.query(k, v);
        }
        match req.call() {
            Ok(r) => return Ok(r.into_json()?),
            // 503 means too many requests: wait and retry.
            Err(ureq::Error::Status(503, _)) if attempt < 2 => std::thread::sleep(Duration::from_secs(2)),
            Err(ureq::Error::Status(code, _)) => return Err(anyhow!(crate::i18n::t("mb_status", &[("code", &code.to_string())]))),
            Err(e) => return Err(anyhow!(crate::i18n::t("mb_down", &[("e", &e.to_string())]))),
        }
    }
    Err(anyhow!(crate::i18n::t("mb_busy", &[])))
}

/// Escapes a value for MusicBrainz's Lucene search syntax.
fn q(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        if matches!(ch, '"' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

fn credit(v: &Value) -> Option<String> {
    let arr = v.get("artist-credit")?.as_array()?;
    let mut s = String::new();
    for c in arr {
        s.push_str(c.get("name").and_then(Value::as_str).unwrap_or_default());
        s.push_str(c.get("joinphrase").and_then(Value::as_str).unwrap_or_default());
    }
    (!s.trim().is_empty()).then(|| s.trim().to_string())
}

fn year(v: &Value) -> Option<u32> {
    v.get("date").or_else(|| v.get("first-release-date"))?.as_str()?.get(..4)?.parse().ok()
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().to_string()
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub score: i64,
    pub recording_id: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub release_id: String,
    pub release_group_id: Option<String>,
    pub album: String,
    pub album_artist: String,
    pub year: Option<u32>,
    pub kind: Option<String>,
    pub country: Option<String>,
    pub track_count: Option<i64>,
}

/// Searches recordings (one track); one row per release (album) it appears on.
pub fn search_recordings(title: &str, artist: &str, album: &str, free: &str) -> Result<Vec<Candidate>> {
    let query = if !free.trim().is_empty() {
        free.trim().to_string()
    } else {
        let mut parts = vec![format!("recording:{}", q(title))];
        if !artist.is_empty() {
            parts.push(format!("artist:{}", q(artist)));
        }
        let mut query = parts.join(" AND ");
        if !album.is_empty() {
            // The album helps the ranking but isn't required.
            query = format!("({query}) OR ({query} AND release:{})", q(album));
        }
        query
    };
    let v = mb_get("recording", &[("query", &query), ("limit", "15")])?;
    Ok(parse_recordings(&v))
}

pub fn parse_recordings(v: &Value) -> Vec<Candidate> {
    let mut out = vec![];
    for r in v.get("recordings").and_then(Value::as_array).into_iter().flatten() {
        let artist = credit(r);
        let releases = r.get("releases").and_then(Value::as_array).cloned().unwrap_or_default();
        // Prefer official albums over compilations.
        let mut rel: Vec<&Value> = releases.iter().collect();
        rel.sort_by_key(|x| {
            let rg = x.get("release-group");
            let primary = rg.and_then(|g| g.get("primary-type")).and_then(Value::as_str).unwrap_or("");
            let compil = rg
                .and_then(|g| g.get("secondary-types"))
                .and_then(Value::as_array)
                .map(|a| !a.is_empty())
                .unwrap_or(false);
            let official = x.get("status").and_then(Value::as_str) == Some("Official");
            (primary != "Album", compil, !official, year(x).unwrap_or(9999))
        });
        for x in rel.into_iter().take(3) {
            out.push(Candidate {
                score: r.get("score").and_then(Value::as_i64).unwrap_or(0),
                recording_id: Some(s(r, "id")),
                title: Some(s(r, "title")),
                artist: artist.clone(),
                release_id: s(x, "id"),
                release_group_id: x.get("release-group").map(|g| s(g, "id")),
                album: s(x, "title"),
                album_artist: credit(x).or_else(|| artist.clone()).unwrap_or_default(),
                year: year(x),
                kind: x.get("release-group").and_then(|g| g.get("primary-type")).and_then(Value::as_str).map(String::from),
                country: x.get("country").and_then(Value::as_str).map(String::from),
                track_count: x.get("track-count").and_then(Value::as_i64),
            });
        }
    }
    out
}

/// Searches albums (releases).
pub fn search_releases(album: &str, artist: &str, free: &str) -> Result<Vec<Candidate>> {
    let query = if !free.trim().is_empty() {
        free.trim().to_string()
    } else if artist.is_empty() {
        format!("release:{}", q(album))
    } else {
        format!("release:{} AND artist:{}", q(album), q(artist))
    };
    let v = mb_get("release", &[("query", &query), ("limit", "15")])?;
    Ok(parse_releases(&v))
}

pub fn parse_releases(v: &Value) -> Vec<Candidate> {
    v.get("releases")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|x| Candidate {
            score: x.get("score").and_then(Value::as_i64).unwrap_or(0),
            recording_id: None,
            title: None,
            artist: None,
            release_id: s(x, "id"),
            release_group_id: x.get("release-group").map(|g| s(g, "id")),
            album: s(x, "title"),
            album_artist: credit(x).unwrap_or_default(),
            year: year(x),
            kind: x.get("release-group").and_then(|g| g.get("primary-type")).and_then(Value::as_str).map(String::from),
            country: x.get("country").and_then(Value::as_str).map(String::from),
            track_count: x.get("track-count").and_then(Value::as_i64),
        })
        .collect()
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTrack {
    pub disc: u32,
    pub position: u32,
    pub title: String,
    pub artist: Option<String>,
}

/// Track list of an album, so titles can be fixed by track number too.
pub fn release_tracks(release_id: &str) -> Result<Vec<ReleaseTrack>> {
    let v = mb_get(&format!("release/{release_id}"), &[("inc", "recordings+artist-credits")])?;
    Ok(parse_release_tracks(&v))
}

pub fn parse_release_tracks(v: &Value) -> Vec<ReleaseTrack> {
    let mut out = vec![];
    for (i, m) in v.get("media").and_then(Value::as_array).into_iter().flatten().enumerate() {
        let disc = m.get("position").and_then(Value::as_u64).unwrap_or(i as u64 + 1) as u32;
        for t in m.get("tracks").and_then(Value::as_array).into_iter().flatten() {
            let rec = t.get("recording");
            out.push(ReleaseTrack {
                disc,
                position: t.get("position").and_then(Value::as_u64).unwrap_or(0) as u32,
                title: t.get("title").and_then(Value::as_str).map(String::from)
                    .or_else(|| rec.map(|r| s(r, "title"))).unwrap_or_default(),
                artist: credit(t).or_else(|| rec.and_then(credit)),
            });
        }
    }
    out
}

/// Downloads the front cover of an album (or of its release group as a fallback).
pub fn fetch_cover(release_id: &str, release_group_id: Option<&str>) -> Result<Vec<u8>> {
    let mut urls = vec![format!("https://coverartarchive.org/release/{release_id}/front-500")];
    if let Some(g) = release_group_id.filter(|g| !g.is_empty()) {
        urls.push(format!("https://coverartarchive.org/release-group/{g}/front-500"));
    }
    for u in urls {
        if let Ok(r) = agent().get(&u).call() {
            let mut buf = Vec::new();
            r.into_reader().take(15_000_000).read_to_end(&mut buf)?;
            if !buf.is_empty() {
                return Ok(buf);
            }
        }
    }
    Err(anyhow!(crate::i18n::t("no_cover", &[])))
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_musicbrainz_json() {
        let rec = json!({"recordings": [{
            "id": "rec1", "score": 100, "title": "Kokomo",
            "artist-credit": [{"name": "The Beach Boys", "joinphrase": ""}],
            "releases": [
                {"id": "comp", "title": "Hits", "status": "Official", "date": "1990",
                 "release-group": {"id": "g0", "primary-type": "Album", "secondary-types": ["Compilation"]},
                 "artist-credit": [{"name": "Various Artists"}]},
                {"id": "r1", "title": "Still Cruisin'", "status": "Official", "date": "1989-08-28", "country": "US", "track-count": 10,
                 "release-group": {"id": "g1", "primary-type": "Album"}}
            ]}]});
        let c = parse_recordings(&rec);
        assert_eq!(c[0].release_id, "r1", "l'album officiel passe avant la compilation");
        assert_eq!(c[0].album_artist, "The Beach Boys");
        assert_eq!(c[0].year, Some(1989));
        assert_eq!(c[0].title.as_deref(), Some("Kokomo"));

        let rel = json!({"releases": [{"id": "r1", "score": 98, "title": "Still Cruisin'",
            "artist-credit": [{"name": "A", "joinphrase": " & "}, {"name": "B"}], "date": "1989", "track-count": 10,
            "release-group": {"id": "g1", "primary-type": "Album"}}]});
        let r = parse_releases(&rel);
        assert_eq!((r[0].album_artist.as_str(), r[0].score, r[0].track_count), ("A & B", 98, Some(10)));

        let tracks = json!({"media": [{"position": 1, "tracks": [
            {"position": 1, "title": "Still Cruisin'", "artist-credit": [{"name": "The Beach Boys"}]},
            {"position": 2, "recording": {"title": "Somewhere Near Japan"}}]}]});
        let t = parse_release_tracks(&tracks);
        assert_eq!(t.len(), 2);
        assert_eq!(t[1].title, "Somewhere Near Japan");
        assert_eq!(q("AC/DC \"live\""), "\"AC/DC \\\"live\\\"\"");
    }
}
