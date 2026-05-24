use sled::Db;
use crate::core::events::SimEvent;

pub struct Database {
    db: Db,
}

impl Database {
    pub fn open(path: &str) -> anyhow::Result<Self> {
        let db = sled::open(path)?;
        Ok(Self { db })
    }

    pub fn save_snapshot(
        &self,
        tick: u64,
        alive: usize,
        groups: usize,
        season: &str,
    ) -> anyhow::Result<()> {
        let tree = self.db.open_tree("snapshots")?;
        let val = serde_json::to_vec(&serde_json::json!({
            "alive": alive,
            "groups": groups,
            "season": season,
        }))?;
        tree.insert(tick.to_be_bytes(), val)?;
        Ok(())
    }

    pub fn log_event(&self, event: &SimEvent) -> anyhow::Result<()> {
        let tree = self.db.open_tree("events")?;
        let id = self.db.generate_id()?;
        let val = serde_json::to_vec(&serde_json::json!({
            "tick": event.tick,
            "event_type": format!("{:?}", event.kind),
            "data": event.data,
        }))?;
        tree.insert(id.to_be_bytes(), val)?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn get_recent_events(&self, limit: usize) -> anyhow::Result<Vec<(u64, String, String)>> {
        let tree = self.db.open_tree("events")?;
        let results = tree
            .iter()
            .rev()
            .take(limit)
            .filter_map(|r| r.ok())
            .filter_map(|(_, v)| {
                let val: serde_json::Value = serde_json::from_slice(&v).ok()?;
                Some((
                    val["tick"].as_u64()?,
                    val["event_type"].as_str()?.to_string(),
                    val["data"].to_string(),
                ))
            })
            .collect();
        Ok(results)
    }

    #[allow(dead_code)]
    pub fn get_snapshots(&self) -> anyhow::Result<Vec<(u64, usize, usize, String)>> {
        let tree = self.db.open_tree("snapshots")?;
        let results = tree
            .iter()
            .filter_map(|r| r.ok())
            .filter_map(|(k, v)| {
                let tick = u64::from_be_bytes(k.as_ref().try_into().ok()?);
                let val: serde_json::Value = serde_json::from_slice(&v).ok()?;
                Some((
                    tick,
                    val["alive"].as_u64()? as usize,
                    val["groups"].as_u64()? as usize,
                    val["season"].as_str()?.to_string(),
                ))
            })
            .collect();
        Ok(results)
    }
}
