use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

use rusqlite::{Connection, params};

use crate::downloads::{DownloadStatus, DownloadUpdate};

const INITIAL_INTERRUPTION_ERROR: &str =
    "This download was interrupted when FluxGet closed. Start a new download to try again.";
const MIGRATION_1: &str = include_str!("../migrations/0001_downloads.sql");

#[derive(Clone)]
pub(crate) struct DownloadStore {
    connection: Arc<Mutex<Connection>>,
}

impl DownloadStore {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!("Could not create the download database directory: {error}")
            })?;
        }

        let connection = Connection::open(path)
            .map_err(|error| format!("Could not open the download database: {error}"))?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|error| format!("Could not configure the download database: {error}"))?;
        connection
            .execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")
            .map_err(|error| format!("Could not configure the download database: {error}"))?;

        let schema_version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|error| format!("Could not read the download database version: {error}"))?;

        if schema_version > 1 {
            return Err(format!(
                "The download database version {schema_version} is newer than this FluxGet version supports."
            ));
        }
        if schema_version == 0 {
            connection
                .execute_batch(MIGRATION_1)
                .map_err(|error| format!("Could not initialize the download database: {error}"))?;
        }

        connection
            .execute(
                "UPDATE downloads
                 SET status = 'failed',
                     error = ?1,
                     bytes_per_second = 0,
                     updated_at = CURRENT_TIMESTAMP
                 WHERE status IN ('downloading', 'paused', 'retrying')",
                [INITIAL_INTERRUPTION_ERROR],
            )
            .map_err(|error| format!("Could not recover interrupted downloads: {error}"))?;

        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    pub(crate) async fn save(&self, update: DownloadUpdate) -> Result<(), String> {
        let store = self.clone();
        tauri::async_runtime::spawn_blocking(move || store.save_sync(update))
            .await
            .map_err(|error| format!("Could not save download metadata: {error}"))?
    }

    pub(crate) async fn list(&self) -> Result<Vec<DownloadUpdate>, String> {
        let store = self.clone();
        tauri::async_runtime::spawn_blocking(move || store.list_sync())
            .await
            .map_err(|error| format!("Could not read download history: {error}"))?
    }

    fn save_sync(&self, update: DownloadUpdate) -> Result<(), String> {
        let bytes_received = i64::try_from(update.bytes_received)
            .map_err(|_| "Download progress exceeds the supported database size.".to_string())?;
        let total_bytes = update
            .total_bytes
            .map(i64::try_from)
            .transpose()
            .map_err(|_| "Download size exceeds the supported database size.".to_string())?;
        let bytes_per_second = i64::try_from(update.bytes_per_second)
            .map_err(|_| "Download speed exceeds the supported database size.".to_string())?;
        let status = update
            .status
            .as_database_value()
            .ok_or_else(|| "Queued downloads are not persisted.".to_string())?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| "The download database lock was poisoned.".to_string())?;

        connection
            .execute(
                "INSERT INTO downloads (
                    id, file_name, status, bytes_received, total_bytes, bytes_per_second, error
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ON CONFLICT(id) DO UPDATE SET
                    file_name = excluded.file_name,
                    status = excluded.status,
                    bytes_received = excluded.bytes_received,
                    total_bytes = excluded.total_bytes,
                    bytes_per_second = excluded.bytes_per_second,
                    error = excluded.error,
                    updated_at = CURRENT_TIMESTAMP",
                params![
                    update.id,
                    update.file_name,
                    status,
                    bytes_received,
                    total_bytes,
                    bytes_per_second,
                    update.error
                ],
            )
            .map_err(|error| format!("Could not save download metadata: {error}"))?;
        Ok(())
    }

    fn list_sync(&self) -> Result<Vec<DownloadUpdate>, String> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| "The download database lock was poisoned.".to_string())?;
        let mut statement = connection
            .prepare(
                "SELECT id, file_name, status, bytes_received, total_bytes, bytes_per_second, error
                 FROM downloads
                 ORDER BY created_at DESC, rowid DESC",
            )
            .map_err(|error| format!("Could not read download history: {error}"))?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, Option<String>>(6)?,
                ))
            })
            .map_err(|error| format!("Could not read download history: {error}"))?;

        let mut downloads = Vec::new();
        for row in rows {
            let (id, file_name, status, bytes_received, total_bytes, bytes_per_second, error) =
                row.map_err(|error| format!("Could not read download history: {error}"))?;
            let status = DownloadStatus::from_database_value(&status).ok_or_else(|| {
                format!("The download database contains an unknown status: {status}")
            })?;

            downloads.push(DownloadUpdate {
                id,
                file_name,
                status,
                bytes_received: u64::try_from(bytes_received)
                    .map_err(|_| "The download database contains invalid progress.".to_string())?,
                total_bytes: total_bytes.map(u64::try_from).transpose().map_err(|_| {
                    "The download database contains an invalid file size.".to_string()
                })?,
                bytes_per_second: u64::try_from(bytes_per_second).map_err(|_| {
                    "The download database contains an invalid download speed.".to_string()
                })?,
                error,
            });
        }

        Ok(downloads)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    fn update(id: &str, status: DownloadStatus) -> DownloadUpdate {
        DownloadUpdate {
            id: id.to_string(),
            file_name: "archive.zip".to_string(),
            status,
            bytes_received: 128,
            total_bytes: Some(512),
            bytes_per_second: 32,
            error: None,
        }
    }

    #[test]
    fn migration_is_idempotent_and_records_round_trip() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("downloads.sqlite3");
        let store = DownloadStore::open(&path).unwrap();
        store
            .save_sync(update("complete-1", DownloadStatus::Completed))
            .unwrap();
        drop(store);

        let store = DownloadStore::open(&path).unwrap();
        let downloads = store.list_sync().unwrap();

        assert_eq!(downloads.len(), 1);
        assert_eq!(downloads[0].id, "complete-1");
        assert_eq!(downloads[0].file_name, "archive.zip");
        assert!(matches!(downloads[0].status, DownloadStatus::Completed));
        assert_eq!(downloads[0].bytes_received, 128);
        assert_eq!(downloads[0].total_bytes, Some(512));
        assert_eq!(downloads[0].bytes_per_second, 32);
    }

    #[test]
    fn reopening_marks_non_terminal_downloads_as_interrupted() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("downloads.sqlite3");
        let store = DownloadStore::open(&path).unwrap();
        store
            .save_sync(update("active-1", DownloadStatus::Downloading))
            .unwrap();
        drop(store);

        let store = DownloadStore::open(&path).unwrap();
        let downloads = store.list_sync().unwrap();

        assert_eq!(downloads.len(), 1);
        assert!(matches!(downloads[0].status, DownloadStatus::Failed));
        assert_eq!(downloads[0].bytes_per_second, 0);
        assert_eq!(
            downloads[0].error.as_deref(),
            Some(INITIAL_INTERRUPTION_ERROR)
        );
    }

    #[test]
    fn queued_downloads_are_not_persisted() {
        let directory = tempdir().unwrap();
        let store = DownloadStore::open(&directory.path().join("downloads.sqlite3")).unwrap();

        assert!(
            store
                .save_sync(update("queued-1", DownloadStatus::Queued))
                .is_err()
        );
        assert!(store.list_sync().unwrap().is_empty());
    }
}
