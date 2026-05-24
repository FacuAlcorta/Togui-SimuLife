use hecs::World;
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::collections::HashMap;

use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;
use crate::entities::factory::AvatarFactory;
use crate::systems::relations;

const MIN_AGE: f32 = 16.0;
const MAX_AGE: f32 = 45.0;
const CONCEPTION_PROB: f32 = 0.006;
const GESTATION_TICKS: u64 = 6_480; // ~0.75 sim years
const PARTNER_RADIUS: i32 = 6;

pub struct ReproductionSystem {
    rng: StdRng,
    /// mother_entity_id → (father_entity_id, conception_tick, generation)
    pregnancies: HashMap<u64, (u64, u64, u32)>,
}

impl ReproductionSystem {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed + 4242),
            pregnancies: HashMap::new(),
        }
    }

    pub fn run(
        &mut self,
        ecs: &mut World,
        bus: &mut EventBus,
        factory: &mut AvatarFactory,
        tick: u64,
    ) {
        // Check completed gestations
        let completed: Vec<(u64, u64, u32)> = self.pregnancies
            .iter()
            .filter_map(|(mother, (father, start, gen))| {
                if tick - start >= GESTATION_TICKS {
                    Some((*mother, *father, *gen))
                } else {
                    None
                }
            })
            .collect();

        for (mother_raw, father_raw, gen) in completed {
            self.pregnancies.remove(&mother_raw);
            self.give_birth(ecs, bus, factory, mother_raw, father_raw, gen, tick);
        }

        // Attempt new conceptions
        let candidates: Vec<hecs::Entity> = ecs
            .query::<(&Identity, &Needs, &LodComponent)>()
            .iter()
            .filter_map(|(e, (id, needs, lod))| {
                let eligible = id.life_stage == LifeStage::Adult
                    && id.age >= MIN_AGE
                    && id.age <= MAX_AGE
                    && needs.hunger < 0.7
                    && needs.thirst < 0.7
                    && lod.level == LodLevel::Full;
                if eligible { Some(e) } else { None }
            })
            .collect();

        for entity in candidates {
            let raw = relations::entity_to_u64(entity);
            if self.pregnancies.contains_key(&raw) {
                continue;
            }
            if self.rng.gen::<f32>() > CONCEPTION_PROB {
                continue;
            }

            let sex = ecs.get::<&Identity>(entity).map(|id| id.sex).unwrap_or(Sex::Male);
            if sex != Sex::Female {
                continue;
            }

            let pos = match ecs.get::<&Position>(entity) {
                Ok(p) => *p,
                Err(_) => continue,
            };

            if let Some(partner) = self.find_partner(ecs, entity, pos) {
                let gen = ecs.get::<&Identity>(entity)
                    .map(|id| id.generation + 1)
                    .unwrap_or(1);
                let partner_raw = relations::entity_to_u64(partner);
                self.pregnancies.insert(raw, (partner_raw, tick, gen));
            }
        }
    }

    fn find_partner(
        &mut self,
        ecs: &World,
        mother: hecs::Entity,
        pos: Position,
    ) -> Option<hecs::Entity> {
        let candidates: Vec<hecs::Entity> = ecs
            .query::<(&Identity, &Position)>()
            .iter()
            .filter_map(|(e, (id, p))| {
                if e == mother { return None; }
                if id.sex != Sex::Male { return None; }
                if id.life_stage != LifeStage::Adult { return None; }
                if id.age < MIN_AGE || id.age > MAX_AGE { return None; }
                let dist = (p.x - pos.x).abs() + (p.y - pos.y).abs();
                if dist <= PARTNER_RADIUS { Some(e) } else { None }
            })
            .collect();

        if candidates.is_empty() {
            return None;
        }
        let idx = self.rng.gen_range(0..candidates.len());
        Some(candidates[idx])
    }

    fn give_birth(
        &mut self,
        ecs: &mut World,
        bus: &mut EventBus,
        factory: &mut AvatarFactory,
        mother_raw: u64,
        father_raw: u64,
        generation: u32,
        tick: u64,
    ) {
        // Locate mother entity by raw id
        let mother_entity = ecs
            .query::<&Identity>()
            .iter()
            .find_map(|(e, _)| {
                if relations::entity_to_u64(e) == mother_raw { Some(e) } else { None }
            });
        let father_entity = ecs
            .query::<&Identity>()
            .iter()
            .find_map(|(e, _)| {
                if relations::entity_to_u64(e) == father_raw { Some(e) } else { None }
            });

        let (Some(mother_e), Some(father_e)) = (mother_entity, father_entity) else {
            return;
        };

        let pos = ecs.get::<&Position>(mother_e).map(|p| *p).unwrap_or(Position { x: 0, y: 0 });
        let p1 = ecs.get::<&Personality>(mother_e).ok().map(|p| (*p).clone());
        let p2 = ecs.get::<&Personality>(father_e).ok().map(|p| (*p).clone());

        let (Some(p1), Some(p2)) = (p1, p2) else { return; };

        let child = factory.spawn_child(
            ecs,
            mother_raw,
            father_raw,
            &p1,
            &p2,
            pos.x,
            pos.y,
            generation,
        );

        // Family links
        relations::link_family(ecs, mother_e, child);
        relations::link_family(ecs, father_e, child);

        let child_name = ecs.get::<&Identity>(child)
            .map(|id| id.name.clone())
            .unwrap_or_default();

        bus.emit(SimEvent::new(
            EventKind::ChildBorn,
            tick,
            serde_json::json!({
                "child":  format!("{:?}", child),
                "name":   child_name,
                "mother": mother_raw,
                "father": father_raw,
                "generation": generation,
                "x": pos.x,
                "y": pos.y,
            }),
        ));
    }
}
