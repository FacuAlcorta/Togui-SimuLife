use hecs::World;
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;
use crate::systems::groups::GroupSystem;
use crate::systems::relations::entity_to_u64;

const SEED_INTERVAL: u64 = 100;
const SPREAD_PROB: f32 = 0.005;
const BELIEF_DECAY: f32 = 0.0003;
const RITUAL_THRESHOLD: f32 = 0.6;
const RITUAL_COOLDOWN: u64 = 8_640; // ~1 sim year
const SPREAD_RADIUS: i32 = 4;

static BELIEF_SEEDS: &[&str] = &[
    "strength_honor",
    "ancestral_piety",
    "nature_harmony",
    "resource_hoarding",
    "collective_sacrifice",
    "trade_prosperity",
    "war_glory",
    "healer_path",
    "knowledge_seeking",
    "family_above_all",
];

pub struct CultureSystem {
    rng: StdRng,
    ritual_cooldowns: std::collections::HashMap<u64, u64>,
}

impl CultureSystem {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed + 8888),
            ritual_cooldowns: std::collections::HashMap::new(),
        }
    }

    pub fn run(
        &mut self,
        ecs: &mut World,
        bus: &mut EventBus,
        group_sys: &mut GroupSystem,
        tick: u64,
    ) {
        if tick % SEED_INTERVAL == 0 {
            self.seed_beliefs(ecs, tick);
        }
        self.propagate_beliefs(ecs, bus, tick);
        self.decay_beliefs(ecs);
        self.trigger_rituals(ecs, bus, tick);
        if tick % 48 == 0 {
            self.update_group_culture(ecs, group_sys);
        }
        if tick % 500 == 0 {
            self.generate_myths(ecs, bus, group_sys, tick);
        }
    }

    fn seed_beliefs(&mut self, ecs: &mut World, _tick: u64) {
        let entities: Vec<hecs::Entity> = ecs
            .query::<(&Identity, &Beliefs)>()
            .iter()
            .filter_map(|(e, (id, beliefs))| {
                if id.life_stage == LifeStage::Adult && beliefs.values.is_empty() {
                    Some(e)
                } else {
                    None
                }
            })
            .collect();

        for entity in entities {
            if self.rng.gen::<f32>() < 0.1 {
                let belief = BELIEF_SEEDS[self.rng.gen_range(0..BELIEF_SEEDS.len())];
                if let Ok(mut beliefs) = ecs.get::<&mut Beliefs>(entity) {
                    beliefs.values.insert(belief.to_string(), self.rng.gen_range(0.1..0.4));
                }
            }
        }
    }

    fn propagate_beliefs(&mut self, ecs: &mut World, bus: &mut EventBus, tick: u64) {
        // Collect propagators
        let propagators: Vec<(hecs::Entity, Position, String, f32, f32)> = ecs
            .query::<(&Identity, &Beliefs, &Position, &Personality, &LodComponent)>()
            .iter()
            .filter_map(|(e, (id, beliefs, pos, pers, lod))| {
                if id.life_stage == LifeStage::Dead || lod.level == LodLevel::Frozen {
                    return None;
                }
                let dominant = beliefs.dominant()?.to_string();
                let strength = *beliefs.values.get(&dominant)?;
                Some((e, *pos, dominant, strength, pers.gregariousness))
            })
            .collect();

        for (entity, pos, belief, strength, sociability) in propagators {
            let prob = SPREAD_PROB * (0.5 + sociability);
            if self.rng.gen::<f32>() > prob { continue; }

            // Find a nearby target
            let target: Option<(hecs::Entity, f32)> = ecs
                .query::<(&Position, &Identity, &Personality)>()
                .iter()
                .find_map(|(e, (p, id, pers))| {
                    if e == entity || id.life_stage == LifeStage::Dead { return None; }
                    let dist = (p.x - pos.x).abs() + (p.y - pos.y).abs();
                    if dist <= SPREAD_RADIUS {
                        Some((e, (pers.curiosity + pers.gregariousness) / 2.0))
                    } else {
                        None
                    }
                });

            if let Some((target_e, receptivity)) = target {
                if self.rng.gen::<f32>() < receptivity * 0.3 {
                    if let Ok(mut tb) = ecs.get::<&mut Beliefs>(target_e) {
                        let current = *tb.values.get(&belief).unwrap_or(&0.0);
                        tb.values.insert(
                            belief.clone(),
                            (current + strength * 0.15).min(1.0),
                        );
                    }
                    bus.emit(SimEvent::new(
                        EventKind::BeliefSpread,
                        tick,
                        serde_json::json!({
                            "from":   entity_to_u64(entity),
                            "to":     entity_to_u64(target_e),
                            "belief": belief,
                        }),
                    ));
                }
            }
        }
    }

    fn decay_beliefs(&self, ecs: &mut World) {
        let entities: Vec<hecs::Entity> = ecs
            .query::<&Beliefs>()
            .iter()
            .map(|(e, _)| e)
            .collect();

        for entity in entities {
            if let Ok(mut beliefs) = ecs.get::<&mut Beliefs>(entity) {
                beliefs.values.retain(|_, v| {
                    *v -= BELIEF_DECAY;
                    *v > 0.0
                });
            }
        }
    }

    fn trigger_rituals(&mut self, ecs: &mut World, bus: &mut EventBus, tick: u64) {
        let entities: Vec<hecs::Entity> = ecs
            .query::<(&Identity, &Beliefs)>()
            .iter()
            .filter_map(|(e, (id, _))| {
                if id.life_stage != LifeStage::Dead { Some(e) } else { None }
            })
            .collect();

        for entity in entities {
            let eid = entity_to_u64(entity);
            let last = *self.ritual_cooldowns.get(&eid).unwrap_or(&0);
            if tick - last < RITUAL_COOLDOWN { continue; }

            let (dominant, strength) = {
                let Ok(beliefs) = ecs.get::<&Beliefs>(entity) else { continue };
                let Some(dom) = beliefs.dominant().map(|s| s.to_string()) else { continue };
                let str = *beliefs.values.get(&dom).unwrap_or(&0.0);
                (dom, str)
            };

            if strength >= RITUAL_THRESHOLD {
                self.ritual_cooldowns.insert(eid, tick);

                // Boost belief in nearby avatars (communal effect)
                let pos = ecs.get::<&Position>(entity).map(|p| *p);
                if let Ok(pos) = pos {
                    let nearby: Vec<hecs::Entity> = ecs
                        .query::<(&Position, &Identity)>()
                        .iter()
                        .filter_map(|(e, (p, id))| {
                            if id.life_stage == LifeStage::Dead { return None; }
                            let dist = (p.x - pos.x).abs() + (p.y - pos.y).abs();
                            if dist <= 5 { Some(e) } else { None }
                        })
                        .collect();

                    for ne in nearby {
                        if let Ok(mut nb) = ecs.get::<&mut Beliefs>(ne) {
                            let cur = *nb.values.get(&dominant).unwrap_or(&0.0);
                            nb.values.insert(dominant.clone(), (cur + 0.05).min(1.0));
                        }
                        if let Ok(mut needs) = ecs.get::<&mut Needs>(ne) {
                            needs.social = (needs.social - 0.2).max(0.0);
                            needs.purpose = (needs.purpose - 0.2).max(0.0);
                        }
                    }
                }

                bus.emit(SimEvent::new(
                    EventKind::RitualPerformed,
                    tick,
                    serde_json::json!({
                        "entity":   eid,
                        "belief":   dominant,
                        "strength": strength,
                    }),
                ));
            }
        }
    }

    fn update_group_culture(&self, ecs: &World, group_sys: &mut GroupSystem) {
        for gd in group_sys.groups.values_mut() {
            let mut belief_totals: std::collections::HashMap<String, f32> =
                std::collections::HashMap::new();

            for mid in &gd.members {
                let entity = ecs.query::<&Identity>().iter()
                    .find_map(|(e, _)| if entity_to_u64(e) == *mid { Some(e) } else { None });
                if let Some(e) = entity {
                    if let Ok(beliefs) = ecs.get::<&Beliefs>(e) {
                        for (belief, strength) in &beliefs.values {
                            *belief_totals.entry(belief.clone()).or_insert(0.0) += strength;
                        }
                    }
                }
            }

            // Top 3 beliefs become culture tags
            let mut sorted: Vec<(String, f32)> = belief_totals.into_iter().collect();
            sorted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            gd.culture_tags = sorted.into_iter().take(3).map(|(k, _)| k).collect();
        }
    }

    fn generate_myths(
        &mut self,
        _ecs: &World,
        bus: &mut EventBus,
        group_sys: &GroupSystem,
        tick: u64,
    ) {
        for gd in group_sys.groups.values() {
            if gd.culture_tags.is_empty() || gd.members.len() < 5 { continue; }
            if self.rng.gen::<f32>() > 0.15 { continue; }

            let tag = &gd.culture_tags[0];
            let myth = format!(
                "The {} tell of the age of {}, when their ancestors {}",
                gd.name,
                tag,
                myth_narrative(tag, &mut self.rng),
            );

            bus.emit(SimEvent::new(
                EventKind::MythCreated,
                tick,
                serde_json::json!({
                    "group":  gd.id,
                    "name":   gd.name,
                    "myth":   myth,
                    "belief": tag,
                }),
            ));
        }
    }
}

fn myth_narrative(belief: &str, rng: &mut StdRng) -> String {
    let narratives: &[&str] = match belief {
        "strength_honor"       => &["proved their valor in the great war", "defeated a mighty beast", "built the first great fortress"],
        "ancestral_piety"      => &["walked with the spirits", "received wisdom from the dead", "built shrines across the land"],
        "nature_harmony"       => &["spoke with animals", "tamed the wildlands", "brought rain in the dry season"],
        "war_glory"            => &["conquered the rival clans", "stood undefeated in battle", "forged weapons from fallen stars"],
        "trade_prosperity"     => &["crossed great distances to trade", "built the first market", "turned enemies into partners"],
        "healer_path"          => &["cured the great plague", "learned the secret of herbs", "saved their kin from death"],
        "knowledge_seeking"    => &["discovered the patterns of the sky", "mapped the unknown lands", "kept the first records"],
        "family_above_all"     => &["survived alone to rebuild their bloodline", "sacrificed all for their children", "united warring kin"],
        _                      => &["faced great trials", "shaped the world as we know it", "left their mark forever"],
    };
    narratives[rng.gen_range(0..narratives.len())].to_string()
}
