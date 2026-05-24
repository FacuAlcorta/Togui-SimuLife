#![allow(dead_code)]
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub world: WorldConfig,
    pub simulation: SimulationConfig,
    pub lod: LodConfig,
    pub seasons: SeasonConfig,
    pub resources: ResourceConfig,
    pub api: ApiConfig,
    pub auth: AuthConfig,
    pub persistence: PersistenceConfig,
    pub lore: LoreConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct WorldConfig {
    pub width: u32,
    pub height: u32,
    pub seed: u64,
    pub chunk_size: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SimulationConfig {
    pub initial_avatars: usize,
    pub tick_rate_ms: u64,
    pub save_interval: u64,
    pub log_interval: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LodConfig {
    pub full_radius: u32,
    pub full_percent: u32,
    pub abstract_percent: u32,
    pub frozen_percent: u32,
    pub full_update_every: u64,
    pub abstract_update_every: u64,
    pub frozen_update_every: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SeasonConfig {
    pub ticks_per_season: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ResourceConfig {
    pub food_regen_rate: f32,
    pub water_regen_rate: f32,
    pub wood_regen_rate: f32,
    pub mineral_regen_rate: f32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ApiConfig {
    pub port: u16,
    pub ws_max_connections: usize,
    pub rate_limit_per_minute: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiry_hours: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct PersistenceConfig {
    pub db_path: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoreConfig {
    pub vault_path: String,
    pub enabled: bool,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let content = std::fs::read_to_string("config/default.toml")
            .unwrap_or_else(|_| include_str!("../../../config/default.toml").to_string());
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
}
