mod core;
mod entities;
mod world;
mod systems;
mod persistence;
mod net;
mod lore;

use std::sync::Arc;
use tokio::sync::{RwLock, broadcast};
use tracing::info;
use rand::Rng;
use rand::SeedableRng;
use base64::{Engine as _, engine::general_purpose};

use crate::core::config::Config;
use crate::core::events::{EventBus, EventKind};
use crate::entities::components::*;
use crate::entities::factory::AvatarFactory;
use crate::net::api::{ApiState, WorldSnapshot, AvatarSummary, GroupSummary, EventSummary};
use crate::persistence::db::Database;
use crate::world::climate::ClimateState;
use crate::systems::groups::GroupSystem;
use crate::systems::conflict::ConflictSystem;
use crate::systems::memory::MemorySystem;
use crate::systems::reproduction::ReproductionSystem;
use crate::systems::culture::CultureSystem;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("sim_server=info")
        .init();

    info!("Loading configuration...");
    let cfg = Config::load()?;

    info!("Opening database: {}", cfg.persistence.db_path);
    let db = Database::open(&cfg.persistence.db_path)?;

    info!("Generating world {}x{}...", cfg.world.width, cfg.world.height);
    let mut ecs = hecs::World::new();
    let world_map = world::generator::generate(&cfg.world, &mut ecs);
    info!("World generated: {} tiles", world_map.tiles.len());

    // Spawn initial population
    let mut factory = AvatarFactory::new(cfg.world.seed);
    let mut spawn_rng = rand::rngs::StdRng::seed_from_u64(cfg.world.seed + 1);
    for _ in 0..cfg.simulation.initial_avatars {
        let x = spawn_rng.gen_range(0..cfg.world.width as i32);
        let y = spawn_rng.gen_range(0..cfg.world.height as i32);
        factory.spawn_random(&mut ecs, x, y);
    }
    info!("Spawned {} avatars", cfg.simulation.initial_avatars);

    // Lore writer (Obsidian vault)
    let mut lore_writer = if cfg.lore.enabled {
        match lore::LoreWriter::new(&cfg.lore.vault_path) {
            Ok(w) => {
                info!("Lore writer active → {}", cfg.lore.vault_path);
                Some(w)
            }
            Err(e) => {
                tracing::warn!("Could not init lore writer: {e}");
                None
            }
        }
    } else {
        None
    };

    // Systems
    let mut climate       = ClimateState::new(cfg.seasons.ticks_per_season);
    let mut bus           = EventBus::new(500);
    let mut ai_sys        = systems::ai::AiSystem::new(cfg.world.seed);
    let mut mem_sys       = MemorySystem::new(cfg.world.seed);
    let mut repro_sys     = ReproductionSystem::new(cfg.world.seed);
    let mut group_sys     = GroupSystem::new(cfg.world.seed);
    let mut conflict_sys  = ConflictSystem::new(cfg.world.seed);
    let mut culture_sys   = CultureSystem::new(cfg.world.seed);

    // Shared API state
    let world_snapshot = Arc::new(RwLock::new(WorldSnapshot::default()));
    let (event_tx, _)  = broadcast::channel::<crate::core::events::SimEvent>(256);

    let world_map_response = Arc::new(build_world_map_response(&ecs, &cfg.world));

    let api_state = ApiState {
        world_state: world_snapshot.clone(),
        event_tx: event_tx.clone(),
        world_map: world_map_response,
    };

    // Start API server
    let port   = cfg.api.port;
    let router = net::api::build_router(api_state);
    tokio::spawn(async move {
        let addr     = format!("0.0.0.0:{}", port);
        info!("API listening on http://{}", addr);
        let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
        axum::serve(listener, router).await.unwrap();
    });

    // ── Main simulation loop ──────────────────────────────────────────
    let mut tick: u64 = 0;
    let tick_duration = std::time::Duration::from_millis(cfg.simulation.tick_rate_ms);

    info!("Simulation started. {} avatars | tick_rate={}ms", cfg.simulation.initial_avatars, cfg.simulation.tick_rate_ms);

    loop {
        let tick_start = std::time::Instant::now();

        // 1. World: resources, climate
        systems::world_system::run(&mut ecs, &mut bus, &mut climate, &cfg.resources, tick);

        // 2. Needs
        systems::needs::run(&mut ecs, &mut bus, &world_map, &climate, tick);

        // 3. Lifecycle
        systems::lifecycle::run(&mut ecs, &mut bus, tick);

        // 4. AI
        ai_sys.run(&mut ecs, &mut bus, &world_map, tick);

        // 5. Memory
        mem_sys.run(&mut ecs, &mut bus, tick);

        // 6. Relationships decay
        systems::relations::run(&mut ecs, &mut bus, tick);

        // 7. Reproduction
        repro_sys.run(&mut ecs, &mut bus, &mut factory, tick);

        // 8. Groups
        group_sys.run(&mut ecs, &mut bus, tick);

        // 9. Conflict
        conflict_sys.run(&mut ecs, &mut bus, &group_sys, tick);

        // 10. Economy
        systems::economy::run(&mut ecs, &mut bus, &mut group_sys, tick);

        // 11. Culture
        culture_sys.run(&mut ecs, &mut bus, &mut group_sys, tick);

        // 12. LOD
        systems::lod::run(&mut ecs, &cfg.lod, tick);

        // 13. Flush events
        let events = bus.flush();

        // 14. Broadcast events
        for event in &events {
            let _ = event_tx.send(event.clone());
        }

        // 14b. Lore writer — process significant events into Obsidian vault
        if let Some(ref mut lw) = lore_writer {
            let year = tick as f64 / 8_640.0;
            lw.process(&events, &group_sys, year, climate.season.name());
        }

        // 15. Persist important events
        for event in &events {
            match event.kind {
                EventKind::AvatarDied
                | EventKind::ChildBorn
                | EventKind::GroupFormed
                | EventKind::GroupDissolved
                | EventKind::ConflictStarted
                | EventKind::RitualPerformed
                | EventKind::MythCreated
                | EventKind::SeasonChanged
                | EventKind::AvatarKilled => {
                    let _ = db.log_event(event);
                }
                _ => {}
            }
        }

        // 16. Periodic snapshot
        if tick % cfg.simulation.save_interval == 0 {
            let alive  = count_alive(&ecs);
            let groups = group_sys.groups.len();
            let _      = db.save_snapshot(tick, alive, groups, climate.season.name());
        }
        // Update API snapshot every 10 ticks for real-time dashboard
        if tick % 10 == 0 {
            let snapshot = build_snapshot(&ecs, &climate, &group_sys, tick, &events);
            *world_snapshot.write().await = snapshot;
        }

        // 17. Console log
        if tick % cfg.simulation.log_interval == 0 {
            let alive  = count_alive(&ecs);
            let groups = group_sys.groups.len();
            let year   = tick as f64 / 8_640.0;
            info!(
                "[T={:>7}] Year {:>5.1} | {:>6} | Pop: {:>4} | Groups: {:>3} | Entities: {}",
                tick, year, climate.season.name(), alive, groups, ecs.len()
            );
        }

        tick += 1;

        let elapsed = tick_start.elapsed();
        if elapsed < tick_duration {
            tokio::time::sleep(tick_duration - elapsed).await;
        }
    }
}

fn build_world_map_response(ecs: &hecs::World, cfg: &crate::core::config::WorldConfig) -> net::api::WorldMapResponse {
    use crate::entities::components::{TileData, Biome};

    let total = (cfg.width * cfg.height) as usize;
    let mut biomes_raw = vec![0u8; total];
    let mut elevations_raw = vec![0u8; total];

    for (_, (pos, tile)) in ecs.query::<(&crate::entities::components::Position, &TileData)>().iter() {
        let idx = (pos.y as usize) * (cfg.width as usize) + (pos.x as usize);
        biomes_raw[idx] = match tile.biome {
            Biome::Mountain => 0,
            Biome::Forest   => 1,
            Biome::River    => 2,
            Biome::Plains   => 3,
            Biome::Desert   => 4,
        };
        elevations_raw[idx] = (tile.elevation * 255.0) as u8;
    }

    net::api::WorldMapResponse {
        width: cfg.width,
        height: cfg.height,
        biomes: general_purpose::STANDARD.encode(&biomes_raw),
        elevations: general_purpose::STANDARD.encode(&elevations_raw),
    }
}

fn count_alive(ecs: &hecs::World) -> usize {
    ecs.query::<&Identity>()
        .iter()
        .filter(|(_, id)| id.life_stage != LifeStage::Dead)
        .count()
}

fn build_snapshot(
    ecs: &hecs::World,
    climate: &ClimateState,
    group_sys: &GroupSystem,
    tick: u64,
    recent_events: &[crate::core::events::SimEvent],
) -> WorldSnapshot {
    let avatars: Vec<AvatarSummary> = ecs
        .query::<(&Identity, &Position, &Health, &GroupMembership, &Beliefs, &Goal)>()
        .iter()
        .filter(|(_, (id, ..))| id.life_stage != LifeStage::Dead)
        .map(|(e, (id, pos, health, gm, beliefs, goal))| AvatarSummary {
            id: format!("{:?}", e),
            name: id.name.clone(),
            x: pos.x,
            y: pos.y,
            age: id.age,
            stage: format!("{:?}", id.life_stage),
            sex: format!("{:?}", id.sex),
            hp: health.hp,
            group_id: gm.group_id,
            dominant_belief: beliefs.dominant().map(|s| s.to_string()),
            action: goal.current_action.clone(),
            stress: health.stress,
        })
        .collect();

    let groups: Vec<GroupSummary> = group_sys.groups.values()
        .map(|gd| GroupSummary {
            id: gd.id,
            name: gd.name.clone(),
            size: gd.members.len(),
            leader_id: gd.leader_id,
            culture_tags: gd.culture_tags.clone(),
            at_war_with: gd.at_war_with.clone(),
        })
        .collect();

    let recent: Vec<EventSummary> = recent_events.iter().take(50)
        .map(|e| EventSummary {
            tick: e.tick,
            kind: format!("{:?}", e.kind),
            data: e.data.clone(),
        })
        .collect();

    WorldSnapshot {
        tick,
        year: tick as f64 / 8_640.0,
        season: climate.season.name().to_string(),
        population: avatars.len(),
        group_count: groups.len(),
        avatars,
        groups,
        recent_events: recent,
    }
}
