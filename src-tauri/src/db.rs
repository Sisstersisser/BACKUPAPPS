use rusqlite::{Connection, Result, params};
use crate::models::{BackupProfile, BackupVersion};

pub fn open(db_path: &str) -> Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    Ok(conn)
}

pub fn migrate(conn: &Connection) -> Result<()> {
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS backups (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            source_path TEXT NOT NULL,
            destination_path TEXT NOT NULL,
            os TEXT NOT NULL,
            created_at TEXT NOT NULL,
            last_updated TEXT,
            version_history_limit INTEGER NOT NULL DEFAULT 5,
            exclusions TEXT NOT NULL DEFAULT '[]',
            metadata TEXT NOT NULL DEFAULT '{}'
        );

        CREATE TABLE IF NOT EXISTS backup_versions (
            id TEXT PRIMARY KEY,
            backup_id TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            path TEXT NOT NULL,
            size_bytes INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (backup_id) REFERENCES backups(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        INSERT OR IGNORE INTO settings (key, value) VALUES
            ('global_storage_limit_gb', '50'),
            ('theme', 'light');
    ")?;
    Ok(())
}

pub fn list_backups(conn: &Connection) -> Result<Vec<BackupProfile>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, source_path, destination_path, os, created_at,
                last_updated, version_history_limit, exclusions, metadata
         FROM backups ORDER BY name ASC"
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(BackupProfile {
            id: row.get(0)?,
            name: row.get(1)?,
            source_path: row.get(2)?,
            destination_path: row.get(3)?,
            os: row.get(4)?,
            created_at: row.get(5)?,
            last_updated: row.get(6)?,
            version_history_limit: row.get(7)?,
            exclusions: serde_json::from_str(&row.get::<_, String>(8)?).unwrap_or_default(),
            metadata: serde_json::from_str(&row.get::<_, String>(9)?).unwrap_or_default(),
        })
    })?;
    rows.collect()
}

pub fn get_backup(conn: &Connection, id: &str) -> Result<BackupProfile> {
    conn.query_row(
        "SELECT id, name, source_path, destination_path, os, created_at,
                last_updated, version_history_limit, exclusions, metadata
         FROM backups WHERE id = ?1",
        params![id],
        |row| {
            Ok(BackupProfile {
                id: row.get(0)?,
                name: row.get(1)?,
                source_path: row.get(2)?,
                destination_path: row.get(3)?,
                os: row.get(4)?,
                created_at: row.get(5)?,
                last_updated: row.get(6)?,
                version_history_limit: row.get(7)?,
                exclusions: serde_json::from_str(&row.get::<_, String>(8)?).unwrap_or_default(),
                metadata: serde_json::from_str(&row.get::<_, String>(9)?).unwrap_or_default(),
            })
        },
    )
}

pub fn insert_backup(conn: &Connection, b: &BackupProfile) -> Result<()> {
    conn.execute(
        "INSERT INTO backups (id, name, source_path, destination_path, os, created_at,
                              last_updated, version_history_limit, exclusions, metadata)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            b.id,
            b.name,
            b.source_path,
            b.destination_path,
            b.os,
            b.created_at,
            b.last_updated,
            b.version_history_limit,
            serde_json::to_string(&b.exclusions).unwrap_or_default(),
            serde_json::to_string(&b.metadata).unwrap_or_default(),
        ],
    )?;
    Ok(())
}

pub fn update_backup(conn: &Connection, b: &BackupProfile) -> Result<()> {
    conn.execute(
        "UPDATE backups SET name=?2, source_path=?3, destination_path=?4, os=?5,
                last_updated=?6, version_history_limit=?7, exclusions=?8, metadata=?9
         WHERE id=?1",
        params![
            b.id,
            b.name,
            b.source_path,
            b.destination_path,
            b.os,
            b.last_updated,
            b.version_history_limit,
            serde_json::to_string(&b.exclusions).unwrap_or_default(),
            serde_json::to_string(&b.metadata).unwrap_or_default(),
        ],
    )?;
    Ok(())
}

pub fn delete_backup(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM backups WHERE id=?1", params![id])?;
    Ok(())
}

pub fn list_versions(conn: &Connection, backup_id: &str) -> Result<Vec<BackupVersion>> {
    let mut stmt = conn.prepare(
        "SELECT id, backup_id, timestamp, path, size_bytes
         FROM backup_versions WHERE backup_id=?1 ORDER BY timestamp DESC"
    )?;
    let rows = stmt.query_map(params![backup_id], |row| {
        Ok(BackupVersion {
            id: row.get(0)?,
            backup_id: row.get(1)?,
            timestamp: row.get(2)?,
            path: row.get(3)?,
            size_bytes: row.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn insert_version(conn: &Connection, v: &BackupVersion) -> Result<()> {
    conn.execute(
        "INSERT INTO backup_versions (id, backup_id, timestamp, path, size_bytes)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![v.id, v.backup_id, v.timestamp, v.path, v.size_bytes],
    )?;
    Ok(())
}

pub fn delete_oldest_versions(conn: &Connection, backup_id: &str, keep: usize) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT id, path FROM backup_versions WHERE backup_id=?1
         ORDER BY timestamp DESC LIMIT -1 OFFSET ?2"
    )?;
    let to_delete: Vec<(String, String)> = stmt
        .query_map(params![backup_id, keep as i64], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<_>>>()?;

    let paths: Vec<String> = to_delete.iter().map(|(_, p)| p.clone()).collect();
    for (id, _) in &to_delete {
        conn.execute("DELETE FROM backup_versions WHERE id=?1", params![id])?;
    }
    Ok(paths)
}

pub fn get_setting(conn: &Connection, key: &str) -> Result<String> {
    conn.query_row(
        "SELECT value FROM settings WHERE key=?1",
        params![key],
        |row| row.get(0),
    )
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value],
    )?;
    Ok(())
}

pub fn total_versions_size(conn: &Connection) -> Result<i64> {
    conn.query_row(
        "SELECT COALESCE(SUM(size_bytes), 0) FROM backup_versions",
        [],
        |row| row.get(0),
    )
}
