use hecs::World;
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;

const DECAY_RATE_BASE: f32 = 0.0004;
const RUMOR_PROB: f32 = 0.015;
const RUMOR_RADIUS: i32 = 4;
// Every ~1 sim year, promote short-term to long-term
const PROMOTE_INTERVAL: u64 = 8_640;

pub struct MemorySystem {
    rng: StdRng,
}

impl MemorySystem {
    pub fn new(seed: u64) -> Self {
        Self { rng: StdRng::seed_from_u64(seed + 777) }
    }

    pub fn run(&mut self, ecs: &mut World, bus: &mut EventBus, tick: u64) {
        // Only run every 5 ticks for performance
        if tick % 5 != 0 {
            return;
        }

        let entities: Vec<hecs::Entity> = ecs
            .query::<(&Identity, &LodComponent)>()
            .iter()
            .filter_map(|(e, (id, lod))| {
                if id.life_stage == LifeStage::Dead { return None; }
                match lod.level {
                    LodLevel::Full | LodLevel::Abstract => Some(e),
                    LodLevel::Frozen => None,
                }
            })
            .collect();

        for entity in &entities {
            self.decay_memories(*entity, ecs);

            // Annual promotion from short-term to long-term
            if tick % PROMOTE_INTERVAL == 0 {
                if let Ok(mut mem) = ecs.get::<&mut Memory>(*entity) {
                    mem.promote_to_long_term();
                }
            }

            // Rumor spreading
            if self.rng.gen::<f32>() < RUMOR_PROB {
                self.spread_rumor(*entity, ecs, bus, tick);
            }
        }
    }

    fn decay_memories(&self, entity: hecs::Entity, ecs: &mut World) {
        if let Ok(mut mem) = ecs.get::<&mut Memory>(entity) {
            // Decay short-term
            mem.short_term.retain_mut(|entry| {
                let rate = DECAY_RATE_BASE / entry.importance.max(0.01);
                entry.decay = (entry.decay + rate).min(1.0);
                entry.decay < 1.0
            });
            // Long-term decays much slower
            for entry in &mut mem.long_term {
                let rate = DECAY_RATE_BASE * 0.1 / entry.importance.max(0.01);
                entry.decay = (entry.decay + rate).min(0.95); // never fully fades
            }
        }
    }

    fn spread_rumor(
        &mut self,
        entity: hecs::Entity,
        ecs: &mut World,
        bus: &mut EventBus,
        tick: u64,
    ) {
        let pos = match ecs.get::<&Position>(entity) {
            Ok(p) => *p,
            Err(_) => return,
        };

        // Pick a memory to spread
        let memory_to_spread = {
            let Ok(mem) = ecs.get::<&Memory>(entity) else { return };
            let all: Vec<MemoryEntry> = mem.short_term.iter()
                .chain(mem.long_term.iter())
                .cloned()
                .collect();
            if all.is_empty() { return; }
            let idx = self.rng.gen_range(0..all.len());
            all[idx].clone()
        };

        // Find a nearby entity to receive the rumor
        let target: Option<hecs::Entity> = ecs
            .query::<(&Position, &Identity)>()
            .iter()
            .find_map(|(e, (p, id))| {
                if e == entity || id.life_stage == LifeStage::Dead { return None; }
                let dist = (p.x - pos.x).abs() + (p.y - pos.y).abs();
                if dist <= RUMOR_RADIUS { Some(e) } else { None }
            });

        if let Some(target_e) = target {
            if let Ok(mut target_mem) = ecs.get::<&mut Memory>(target_e) {
                let rumor = MemoryEntry {
                    kind: memory_to_spread.kind.clone(),
                    actor_id: memory_to_spread.actor_id,
                    target_id: memory_to_spread.target_id,
                    emotional_impact: memory_to_spread.emotional_impact * 0.7,
                    importance: memory_to_spread.importance * 0.6,
                    tick,
                    decay: memory_to_spread.decay,
                };
                target_mem.add_short_term(rumor);
                bus.emit(SimEvent::new(
                    EventKind::RumorSpread,
                    tick,
                    serde_json::json!({
                        "from": format!("{:?}", entity),
                        "to":   format!("{:?}", target_e),
                        "kind": format!("{:?}", memory_to_spread.kind),
                    }),
                ));
            }
        }
    }

    /// Record an event into an avatar's short-term memory.
    pub fn record(
        ecs: &mut World,
        entity: hecs::Entity,
        kind: MemoryKind,
        actor_id: Option<u64>,
        target_id: Option<u64>,
        impact: f32,
        importance: f32,
        tick: u64,
    ) {
        if let Ok(mut mem) = ecs.get::<&mut Memory>(entity) {
            mem.add_short_term(MemoryEntry {
                kind,
                actor_id,
                target_id,
                emotional_impact: impact,
                importance,
                tick,
                decay: 0.0,
            });
        }
    }
}
