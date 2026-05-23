use rusqlite::{Connection, params};
use crate::core::events::SimEvent;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &str) -> anyhow::Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> anyhow::Result<()> {
        self.conn.execute_batch("
            CREATE TABLE IF NOT EXISTS snapshots (
                tick        INTEGER PRIMARY KEY,
                alive       INTEGER,
                groups      INTEGER,
                season      TEXT,
                timestamp   TEXT DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS events_log (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                tick        INTEGER NOT NULL,
                event_type  TEXT NOT NULL,
                data        TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_events_tick ON events_log(tick);
            CREATE INDEX IF NOT EXISTS idx_events_type ON events_log(event_type);
        ")?;
        Ok(())
    }

    pub fn save_snapshot(
        &self,
        tick: u64,
        alive: usize,
        groups: usize,
        season: &str,
    ) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO snapshots (tick, alive, groups, season) VALUES (?1, ?2, ?3, ?4)",
            params![tick as i64, alive as i64, groups as i64, season],
        )?;
        Ok(())
    }

    pub fn log_event(&self, event: &SimEvent) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT INTO events_log (tick, event_type, data) VALUES (?1, ?2, ?3)",
            params![
                event.tick as i64,
                format!("{:?}", event.kind),
                event.data.to_string()
            ],
        )?;
        Ok(())
    }

    pub fn get_recent_events(&self, limit: usize) -> anyhow::Result<Vec<(u64, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT tick, event_type, data FROM events_log ORDER BY tick DESC LIMIT ?1"
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok((
                row.get::<_, i64>(0)? as u64,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn get_snapshots(&self) -> anyhow::Result<Vec<(u64, usize, usize, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT tick, alive, groups, season FROM snapshots ORDER BY tick ASC"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)? as u64,
                row.get::<_, i64>(1)? as usize,
                row.get::<_, i64>(2)? as usize,
                row.get::<_, String>(3)?,
            ))
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }
}
