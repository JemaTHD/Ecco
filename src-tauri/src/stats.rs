//! "Year in review" style listening stats, computed continuously over rolling periods.
//! Each period is recomputed at most once every 24 h, then served from a SQLite cache.

use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::db::now;

pub const REFRESH_SECS: i64 = 24 * 3600;
/// A listen counts as a play after 30 s.
const MIN_PLAY: f64 = 30.0;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Ranked {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub cover: Option<String>,
    pub track_id: Option<i64>,
    pub plays: i64,
    pub minutes: f64,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Bucket {
    pub label: String,
    pub minutes: f64,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub period: String,
    pub computed_at: i64,
    pub next_update: i64,
    pub from: i64,
    pub to: i64,
    pub minutes: f64,
    pub prev_minutes: f64,
    pub plays: i64,
    pub tracks: i64,
    pub artists: i64,
    pub albums: i64,
    pub discoveries: i64,
    pub active_days: i64,
    pub best_streak: i64,
    pub top_hour: Option<i64>,
    pub top_weekday: Option<i64>,
    pub top_genre: Option<String>,
    pub top_tracks: Vec<Ranked>,
    pub top_artists: Vec<Ranked>,
    pub top_albums: Vec<Ranked>,
    pub hours: Vec<f64>,
    pub trend: Vec<Bucket>,
}

pub fn init(c: &Connection) -> Result<()> {
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS listens (
            id         INTEGER PRIMARY KEY,
            track_id   INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
            started_at INTEGER NOT NULL,
            seconds    REAL NOT NULL DEFAULT 0
         );
         CREATE INDEX IF NOT EXISTS idx_listens_time ON listens(started_at);
         CREATE TABLE IF NOT EXISTS stats_cache (
            period      TEXT PRIMARY KEY,
            computed_at INTEGER NOT NULL,
            json        TEXT NOT NULL
         );",
    )?;
    Ok(())
}

/// Records or updates a listen. Returns the id to reuse for the next updates.
pub fn log_listen(c: &Connection, listen_id: Option<i64>, track_id: i64, started_at: i64, seconds: f64) -> Result<i64> {
    if let Some(id) = listen_id {
        let n = c.execute("UPDATE listens SET seconds = ? WHERE id = ?", params![seconds, id])?;
        if n > 0 {
            return Ok(id);
        }
    }
    c.execute(
        "INSERT INTO listens(track_id, started_at, seconds) VALUES (?, ?, ?)",
        params![track_id, started_at, seconds],
    )?;
    Ok(c.last_insert_rowid())
}

/// Start and end of the (rolling) period, and start of the previous period of the same length.
fn range(period: &str, now: i64, c: &Connection) -> Result<(i64, i64, i64)> {
    let day = 86400;
    let from = match period {
        "week" => now - 7 * day,
        "month" => now - 30 * day,
        "year" => now - 365 * day,
        "calendar" => c.query_row("SELECT CAST(strftime('%s', date('now', 'localtime', 'start of year'), 'utc') AS INTEGER)", [], |r| r.get(0))?,
        _ => c
            .query_row("SELECT MIN(started_at) FROM listens", [], |r| r.get::<_, Option<i64>>(0))?
            .unwrap_or(now),
    };
    Ok((from, now, from - (now - from)))
}

pub const PERIODS: [&str; 5] = ["week", "month", "year", "calendar", "all"];

fn store(c: &Connection, period: &str, s: &Stats, t: i64) -> Result<()> {
    c.execute(
        "INSERT OR REPLACE INTO stats_cache(period, computed_at, json) VALUES (?, ?, ?)",
        params![period, t, serde_json::to_string(s)?],
    )?;
    Ok(())
}

pub fn get(c: &Connection, period: &str, force: bool) -> Result<Stats> {
    let t = now();
    if !force {
        let cached: Option<(i64, String)> = c
            .query_row(
                "SELECT computed_at, json FROM stats_cache WHERE period = ?",
                [period],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((at, json)) = cached {
            if t - at < REFRESH_SECS {
                if let Ok(s) = serde_json::from_str::<Stats>(&json) {
                    return Ok(s);
                }
            }
        }
    }
    // Manual refresh: recompute every period at once.
    if force {
        for p in PERIODS.iter().filter(|p| **p != period) {
            store(c, p, &compute(c, p, t)?, t)?;
        }
    }
    let s = compute(c, period, t)?;
    store(c, period, &s, t)?;
    Ok(s)
}

fn compute(c: &Connection, period: &str, t: i64) -> Result<Stats> {
    let (from, to, prev_from) = range(period, t, c)?;
    let p = params![from, to];
    let one = |sql: &str| -> Result<f64> {
        Ok(c.query_row(sql, params![from, to], |r| r.get::<_, Option<f64>>(0))?.unwrap_or(0.0))
    };
    let int = |sql: &str| -> Result<i64> { Ok(c.query_row(sql, params![from, to], |r| r.get::<_, Option<i64>>(0))?.unwrap_or(0)) };

    const W: &str = "FROM listens l JOIN tracks t ON t.id = l.track_id WHERE l.started_at >= ?1 AND l.started_at < ?2";
    let minutes = one(&format!("SELECT SUM(l.seconds) / 60.0 {W}"))?;
    let prev_minutes = c
        .query_row(
            "SELECT SUM(seconds) / 60.0 FROM listens WHERE started_at >= ? AND started_at < ?",
            params![prev_from, from],
            |r| r.get::<_, Option<f64>>(0),
        )?
        .unwrap_or(0.0);
    let plays = int(&format!("SELECT COUNT(*) {W} AND l.seconds >= {MIN_PLAY}"))?;
    let tracks = int(&format!("SELECT COUNT(DISTINCT l.track_id) {W}"))?;
    let artists = int(&format!("SELECT COUNT(DISTINCT lower(t.album_artist)) {W}"))?;
    let albums = int(&format!("SELECT COUNT(DISTINCT lower(t.album_artist) || char(0) || lower(t.album)) {W}"))?;
    let discoveries = int(&format!(
        "SELECT COUNT(DISTINCT l.track_id) {W} AND NOT EXISTS
           (SELECT 1 FROM listens o WHERE o.track_id = l.track_id AND o.started_at < ?1)"
    ))?;

    // Tops
    let top = |sql: String, kind: &str| -> Result<Vec<Ranked>> {
        let mut st = c.prepare(&sql)?;
        let rows = st.query_map(p, |r| {
            Ok(Ranked {
                key: r.get(0)?,
                title: r.get(1)?,
                subtitle: r.get(2)?,
                cover: r.get(3)?,
                track_id: if kind == "track" { r.get(4)? } else { None },
                plays: r.get(5)?,
                minutes: r.get::<_, f64>(6)? / 60.0,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    };
    let agg = format!("SUM(CASE WHEN l.seconds >= {MIN_PLAY} THEN 1 ELSE 0 END) AS plays, SUM(l.seconds) AS secs");
    let top_tracks = top(
        format!("SELECT CAST(t.id AS TEXT), t.title, t.artist, t.cover, t.id, {agg} {W} GROUP BY t.id ORDER BY plays DESC, secs DESC LIMIT 10"),
        "track",
    )?;
    let top_artists = top(
        format!("SELECT lower(t.album_artist), t.album_artist, COUNT(DISTINCT l.track_id) || ' morceaux', MAX(t.cover), NULL, {agg} {W} GROUP BY lower(t.album_artist) ORDER BY secs DESC LIMIT 10"),
        "artist",
    )?;
    let top_albums = top(
        format!("SELECT lower(t.album_artist) || char(0) || lower(t.album), t.album, t.album_artist, MAX(t.cover), NULL, {agg} {W} GROUP BY lower(t.album_artist), lower(t.album) ORDER BY secs DESC LIMIT 10"),
        "album",
    )?;
    let top_genre: Option<String> = c
        .query_row(
            &format!("SELECT t.genre {W} AND t.genre IS NOT NULL GROUP BY lower(t.genre) ORDER BY SUM(l.seconds) DESC LIMIT 1"),
            p,
            |r| r.get(0),
        )
        .optional()?;

    // Hours of the day (local time)
    let mut hours = vec![0.0; 24];
    {
        let mut st = c.prepare(&format!(
            "SELECT CAST(strftime('%H', l.started_at, 'unixepoch', 'localtime') AS INTEGER), SUM(l.seconds) / 60.0 {W} GROUP BY 1"
        ))?;
        for r in st.query_map(p, |r| Ok((r.get::<_, i64>(0)?, r.get::<_, f64>(1)?)))? {
            let (h, m) = r?;
            if (0..24).contains(&h) {
                hours[h as usize] = m;
            }
        }
    }
    let top_hour = hours
        .iter()
        .enumerate()
        .filter(|(_, m)| **m > 0.0)
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(h, _)| h as i64);
    let top_weekday: Option<i64> = c
        .query_row(
            &format!("SELECT CAST(strftime('%w', l.started_at, 'unixepoch', 'localtime') AS INTEGER) {W} GROUP BY 1 ORDER BY SUM(l.seconds) DESC LIMIT 1"),
            p,
            |r| r.get(0),
        )
        .optional()?;

    // Active days and longest streak
    let days: Vec<i64> = {
        let mut st = c.prepare(&format!(
            "SELECT DISTINCT CAST(julianday(date(l.started_at, 'unixepoch', 'localtime')) AS INTEGER) {W} ORDER BY 1"
        ))?;
        let v = st.query_map(p, |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        v
    };
    let mut best_streak = 0;
    let mut cur = 0;
    for (i, d) in days.iter().enumerate() {
        cur = if i > 0 && *d == days[i - 1] + 1 { cur + 1 } else { 1 };
        best_streak = best_streak.max(cur);
    }

    // Trend: per day (week, month) or per month (year, all time)
    let by_month = !matches!(period, "week" | "month");
    let fmt = if by_month { "%Y-%m" } else { "%Y-%m-%d" };
    let trend: Vec<Bucket> = {
        let mut st = c.prepare(&format!(
            "SELECT strftime('{fmt}', l.started_at, 'unixepoch', 'localtime'), SUM(l.seconds) / 60.0 {W} GROUP BY 1 ORDER BY 1"
        ))?;
        let v = st
            .query_map(p, |r| Ok(Bucket { label: r.get(0)?, minutes: r.get(1)? }))?
            .collect::<rusqlite::Result<_>>()?;
        v
    };

    Ok(Stats {
        period: period.to_string(),
        computed_at: t,
        next_update: t + REFRESH_SECS,
        from,
        to,
        minutes,
        prev_minutes,
        plays,
        tracks,
        artists,
        albums,
        discoveries,
        active_days: days.len() as i64,
        best_streak,
        top_hour,
        top_weekday,
        top_genre,
        top_tracks,
        top_artists,
        top_albums,
        hours,
        trend,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_and_caches() {
        let dir = std::env::temp_dir().join(format!("ecco-stats-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let c = crate::db::open(&dir.join("s.db")).unwrap();
        let f = crate::db::add_folder(&c, "/m").unwrap();
        for (i, artist) in ["A", "A", "B"].iter().enumerate() {
            c.execute(
                "INSERT INTO tracks(folder_id,path,title,artist,album,album_artist,genre,mtime,size,added_at) VALUES (?,?,?,?,?,?,'Pop',0,0,0)",
                params![f, format!("/m/{i}"), format!("T{i}"), artist, "Alb", artist],
            ).unwrap();
        }
        let t = now();
        // Track 1: 3 full listens, track 3: 1 listen, track 2: skipped after 5 s
        for k in 0..3 { log_listen(&c, None, 1, t - 3600 * (k + 1), 200.0).unwrap(); }
        log_listen(&c, None, 3, t - 86400, 400.0).unwrap();
        let id = log_listen(&c, None, 2, t - 100, 2.0).unwrap();
        assert_eq!(log_listen(&c, Some(id), 2, t - 100, 5.0).unwrap(), id);
        // An old listen, outside the week
        log_listen(&c, None, 3, t - 20 * 86400, 600.0).unwrap();

        let s = get(&c, "week", false).unwrap();
        assert_eq!(s.plays, 4);
        assert!((s.minutes - (600.0 + 400.0 + 5.0) / 60.0).abs() < 1e-6);
        assert_eq!(s.tracks, 3);
        assert_eq!(s.artists, 2);
        assert_eq!(s.top_tracks[0].track_id, Some(1));
        assert_eq!(s.top_tracks[0].plays, 3);
        assert_eq!(s.top_artists[0].title, "A");
        assert_eq!(s.top_genre.as_deref(), Some("Pop"));
        assert_eq!(s.discoveries, 2, "le morceau 3 avait déjà été écouté avant la semaine");
        assert!(s.top_hour.is_some());
        assert!(s.best_streak >= 1);

        // The cache is served until 24 h have passed
        log_listen(&c, None, 1, t - 10, 300.0).unwrap();
        assert_eq!(get(&c, "week", false).unwrap().plays, 4);
        assert_eq!(get(&c, "week", true).unwrap().plays, 5);
        // the manual refresh updated the other periods too
        assert_eq!(get(&c, "month", false).unwrap().plays, 6, "inclut l'écoute d'il y a 20 jours et la nouvelle");
        let cal = get(&c, "calendar", false).unwrap();
        assert!(cal.from <= t && cal.from > t - 367 * 86400);
        let all = get(&c, "all", false).unwrap();
        assert!((all.minutes - s.minutes - 300.0 / 60.0 - 10.0).abs() < 1e-6);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
