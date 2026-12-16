use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

pub struct DbState {
    pub conn: Mutex<Connection>,
    pub cache_dir: PathBuf,
}

#[derive(Serialize, Deserialize)]
pub struct CacheStats {
    pub files_count: usize,
    pub total_bytes: u64,
}

pub fn init_db() -> Result<DbState, String> {
    let base_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("SoundLite");
    let cache_dir = base_dir.join("cache").join("covers");
    fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;

    let db_path = base_dir.join("soundlite.db");
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;

    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        CREATE TABLE IF NOT EXISTS kv_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS search_history (
            term TEXT PRIMARY KEY,
            updated_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS recent_tracks (
            track_id TEXT PRIMARY KEY,
            payload_json TEXT NOT NULL,
            played_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS cover_cache (
            url TEXT PRIMARY KEY,
            file_path TEXT NOT NULL,
            size_bytes INTEGER NOT NULL,
            last_used INTEGER NOT NULL
        );
        ",
    )
    .map_err(|e| e.to_string())?;

    Ok(DbState {
        conn: Mutex::new(conn),
        cache_dir,
    })
}

#[tauri::command]
pub fn db_get_kv(state: State<'_, DbState>, key: String) -> Result<Option<String>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT value FROM kv_settings WHERE key = ?1")
        .map_err(|e| e.to_string())?;
    let mut rows = stmt.query(params![key]).map_err(|e| e.to_string())?;
    if let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let val: String = row.get(0).map_err(|e| e.to_string())?;
        Ok(Some(val))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn db_set_kv(state: State<'_, DbState>, key: String, value: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO kv_settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn db_add_search_term(state: State<'_, DbState>, term: String) -> Result<(), String> {
    let clean = term.trim().to_string();
    if clean.is_empty() {
        return Ok(());
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO search_history (term, updated_at) VALUES (?1, ?2)
         ON CONFLICT(term) DO UPDATE SET updated_at = excluded.updated_at",
        params![clean, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn db_get_search_history(state: State<'_, DbState>) -> Result<Vec<String>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT term FROM search_history ORDER BY updated_at DESC LIMIT 15")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for r in rows {
        if let Ok(term) = r {
            out.push(term);
        }
    }
    Ok(out)
}

#[tauri::command]
pub fn db_get_cache_stats(state: State<'_, DbState>) -> Result<CacheStats, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let (count, total): (i64, i64) = conn
        .query_row(
            "SELECT COUNT(*), COALESCE(SUM(size_bytes), 0) FROM cover_cache",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| e.to_string())?;
    Ok(CacheStats {
        files_count: count.max(0) as usize,
        total_bytes: total.max(0) as u64,
    })
}

#[tauri::command]
pub fn db_clear_cache(state: State<'_, DbState>) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM cover_cache", [])
        .map_err(|e| e.to_string())?;
    if state.cache_dir.exists() {
        for entry in fs::read_dir(&state.cache_dir).map_err(|e| e.to_string())? {
            if let Ok(ent) = entry {
                let _ = fs::remove_file(ent.path());
            }
        }
    }
    Ok(())
}
