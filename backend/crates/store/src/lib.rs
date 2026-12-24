//! Persistence: sqlite, one file, schema owned by versioned migrations.
//!
//! The store knows storage, not rules: it writes the rows it is handed and reads them back.
//! Domain rules live in `sporvaerk-core`.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A stored tool: its name, its measured thickness and its stations, if any.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tool {
    pub id: i64,
    pub name: String,
    pub thickness_mm: Option<f64>,
    pub stations: Vec<Station>,
}

/// One stored thickness station, in millimetres along the profile axis.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Station {
    pub u: f64,
    pub thickness_mm: f64,
}

/// A store created from a file path. `:memory:` works for tests.
pub struct Store {
    conn: Connection,
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("no tool with id {0}")]
    NotFound(i64),
}

/// Ordered schema migrations. Each entry is applied once, tracked by `PRAGMA user_version`.
const MIGRATIONS: &[&str] = &[
    // 0 -> 1: the tools table and their stations.
    "
    CREATE TABLE tools (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        thickness_mm REAL
    );
    CREATE TABLE thickness_stations (
        tool_id INTEGER NOT NULL REFERENCES tools(id) ON DELETE CASCADE,
        ordinal INTEGER NOT NULL,
        u REAL NOT NULL,
        thickness_mm REAL NOT NULL,
        PRIMARY KEY (tool_id, ordinal)
    );
    ",
];

impl Store {
    /// Open (or create) the store at `path` and migrate it to the current schema.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    /// An in-memory store, for tests and probes.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let mut store = Store { conn };
        store.migrate()?;
        Ok(store)
    }

    fn version(&self) -> Result<i64, StoreError> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?)
    }

    /// Apply every migration the database has not seen, each in its own transaction, and
    /// record the new version. Re-opening a store at the current version does nothing.
    pub fn migrate(&mut self) -> Result<(), StoreError> {
        let mut version = self.version()?;
        while (version as usize) < MIGRATIONS.len() {
            let sql = MIGRATIONS[version as usize];
            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", version + 1)?;
            tx.commit()?;
            version += 1;
        }
        Ok(())
    }

    /// Create a tool with its optional thickness.
    pub fn create_tool(
        &mut self,
        name: &str,
        thickness_mm: Option<f64>,
    ) -> Result<Tool, StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO tools (name, thickness_mm) VALUES (?1, ?2)",
            rusqlite::params![name, thickness_mm],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(Tool {
            id,
            name: name.to_string(),
            thickness_mm,
            stations: Vec::new(),
        })
    }

    /// Read one tool and its stations, ordered along the profile axis.
    pub fn get_tool(&self, id: i64) -> Result<Tool, StoreError> {
        let mut tool = self
            .conn
            .query_row(
                "SELECT id, name, thickness_mm FROM tools WHERE id = ?1",
                [id],
                |row| {
                    Ok(Tool {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        thickness_mm: row.get(2)?,
                        stations: Vec::new(),
                    })
                },
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => StoreError::NotFound(id),
                other => StoreError::Sqlite(other),
            })?;
        let mut stmt = self.conn.prepare(
            "SELECT u, thickness_mm FROM thickness_stations WHERE tool_id = ?1 ORDER BY ordinal",
        )?;
        tool.stations = stmt
            .query_map([id], |row| {
                Ok(Station {
                    u: row.get(0)?,
                    thickness_mm: row.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(tool)
    }

    /// Every tool, ordered by id.
    pub fn list_tools(&self) -> Result<Vec<Tool>, StoreError> {
        let mut stmt = self.conn.prepare("SELECT id FROM tools ORDER BY id")?;
        let ids: Vec<i64> = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let mut tools = Vec::with_capacity(ids.len());
        for id in ids {
            tools.push(self.get_tool(id)?);
        }
        Ok(tools)
    }

    /// Replace a tool's thickness stations with `stations`, in order.
    pub fn replace_stations(
        &mut self,
        tool_id: i64,
        stations: &[Station],
    ) -> Result<Tool, StoreError> {
        // A tool that does not exist is an error, not an orphaned insert.
        self.get_tool(tool_id)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM thickness_stations WHERE tool_id = ?1",
            [tool_id],
        )?;
        for (i, s) in stations.iter().enumerate() {
            tx.execute(
                "INSERT INTO thickness_stations (tool_id, ordinal, u, thickness_mm) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![tool_id, i as i64, s.u, s.thickness_mm],
            )?;
        }
        tx.commit()?;
        self.get_tool(tool_id)
    }

    /// Delete a tool and its stations. Returns whether a row was removed.
    pub fn delete_tool(&mut self, id: i64) -> Result<bool, StoreError> {
        let n = self.conn.execute("DELETE FROM tools WHERE id = ?1", [id])?;
        Ok(n > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_store_is_migrated_to_the_current_version() {
        let store = Store::open_in_memory().unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        assert!(store.list_tools().unwrap().is_empty());
    }

    #[test]
    fn a_tool_round_trips_through_sqlite() {
        let mut store = Store::open_in_memory().unwrap();
        let created = store.create_tool("Bahco 2101G-160", Some(20.0)).unwrap();
        let read = store.get_tool(created.id).unwrap();
        assert_eq!(read.name, "Bahco 2101G-160");
        assert_eq!(read.thickness_mm, Some(20.0));
    }

    #[test]
    fn stations_replace_and_stay_ordered() {
        let mut store = Store::open_in_memory().unwrap();
        let tool = store.create_tool("driver", None).unwrap();
        store
            .replace_stations(
                tool.id,
                &[
                    Station {
                        u: 0.0,
                        thickness_mm: 33.0,
                    },
                    Station {
                        u: 30.0,
                        thickness_mm: 13.0,
                    },
                ],
            )
            .unwrap();
        let read = store.get_tool(tool.id).unwrap();
        assert_eq!(read.stations.len(), 2);
        assert_eq!(read.stations[0].u, 0.0);
        assert_eq!(read.stations[1].thickness_mm, 13.0);

        // Replacing removes the previous rows rather than appending.
        store
            .replace_stations(
                tool.id,
                &[Station {
                    u: 5.0,
                    thickness_mm: 20.0,
                }],
            )
            .unwrap();
        let read = store.get_tool(tool.id).unwrap();
        assert_eq!(read.stations.len(), 1);
        assert_eq!(read.stations[0].u, 5.0);
    }

    #[test]
    fn deleting_a_tool_removes_its_stations() {
        let mut store = Store::open_in_memory().unwrap();
        let tool = store.create_tool("x", None).unwrap();
        store
            .replace_stations(
                tool.id,
                &[Station {
                    u: 1.0,
                    thickness_mm: 2.0,
                }],
            )
            .unwrap();
        assert!(store.delete_tool(tool.id).unwrap());
        assert!(matches!(
            store.get_tool(tool.id),
            Err(StoreError::NotFound(_))
        ));
        let remaining: i64 = store
            .conn
            .query_row("SELECT COUNT(*) FROM thickness_stations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(remaining, 0);
    }

    #[test]
    fn a_missing_tool_is_not_found_not_a_sqlite_error() {
        let store = Store::open_in_memory().unwrap();
        assert!(matches!(store.get_tool(42), Err(StoreError::NotFound(42))));
    }

    #[test]
    fn a_file_store_reopens_with_its_rows_and_version() {
        let dir = std::env::temp_dir().join(format!("sporvaerk-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("reopen.db");
        let _ = std::fs::remove_file(&path);
        {
            let mut store = Store::open(&path).unwrap();
            store.create_tool("kept", Some(1.5)).unwrap();
        }
        let store = Store::open(&path).unwrap();
        assert_eq!(store.version().unwrap(), MIGRATIONS.len() as i64);
        assert_eq!(store.list_tools().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
