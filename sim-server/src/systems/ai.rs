use std::collections::HashMap;
use hecs::World;
use rand::Rng;
use rand::rngs::StdRng;

use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;
use crate::systems::relations::{self, entity_to_u64};
use crate::world::generator::WorldMap;

const FRIEND_GROW: f32 = 0.03;

pub struct AiSystem {
    rng: StdRng,
}

impl AiSystem {
    pub fn new(seed: u64) -> Self {
        use rand::SeedableRng;
        Self { rng: StdRng::seed_from_u64(seed + 9999) }
    }

    pub fn run(&mut self, ecs: &mut World, bus: &mut EventBus, world_map: &WorldMap, tick: u64) {
        let entities: Vec<hecs::Entity> = ecs
            .query::<(&Identity, &LodComponent)>()
            .iter()
            .filter_map(|(e, (id, lod))| {
                if id.life_stage == LifeStage::Dead
                    || id.life_stage == LifeStage::Infant
                {
                    return None;
                }
                match lod.level {
                    LodLevel::Full => Some(e),
                    LodLevel::Abstract => if tick % 10 == 0 { Some(e) } else { None },
                    LodLevel::Frozen => None,
                }
            })
            .collect();

        for entity in entities {
            self.decide_and_act(entity, ecs, bus, world_map, tick);
        }
    }

    fn decide_and_act(
        &mut self,
        entity: hecs::Entity,
        ecs: &mut World,
        bus: &mut EventBus,
        world_map: &WorldMap,
        tick: u64,
    ) {
        let needs = match ecs.get::<&Needs>(entity) {
            Ok(n) => (*n).clone(),
            Err(_) => return,
        };
        let pers = match ecs.get::<&Personality>(entity) {
            Ok(p) => (*p).clone(),
            Err(_) => return,
        };
        let pos = match ecs.get::<&Position>(entity) {
            Ok(p) => *p,
            Err(_) => return,
        };

        // Scan nearby entities using relations to detect threats and friends
        let (threat_score, friend_bonus, nearest_enemy_pos) =
            self.scan_social_context(entity, ecs, pos);

        // Score actions
        let forage_score     = needs.hunger.powi(2) * 10.0;
        let seek_water_score = needs.thirst.powi(2) * 12.0;
        let rest_score       = needs.sleep.powi(2) * 8.0;
        // Friends nearby amplify the social drive
        let socialize_score  = needs.social * pers.gregariousness * 6.0 * (1.0 + friend_bonus);
        // Anxious avatars flee harder from known enemies
        let flee_score       = if nearest_enemy_pos.is_some() {
            threat_score * (1.0 + pers.anxiety_propensity)
        } else {
            0.0
        };
        let idle_score       = 0.5_f32;

        let best = [
            ("forage",     forage_score),
            ("seek_water", seek_water_score),
            ("rest",       rest_score),
            ("socialize",  socialize_score),
            ("flee",       flee_score),
            ("idle",       idle_score),
        ]
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .map(|(name, _)| *name)
        .unwrap_or("idle");

        if let Ok(mut goal) = ecs.get::<&mut Goal>(entity) {
            goal.current_action = Some(best.to_string());
        }

        match best {
            "forage"     => self.action_forage(entity, ecs, bus, world_map, pos, tick),
            "seek_water" => self.action_seek_water(entity, ecs, bus, world_map, pos, tick),
            "rest"       => self.action_rest(entity, ecs, tick),
            "socialize"  => self.action_socialize(entity, ecs, bus, pos, tick),
            "flee"       => if let Some(ep) = nearest_enemy_pos {
                self.action_flee(entity, ecs, world_map, pos, ep);
            },
            _            => {}
        }
    }

    /// Returns (threat_score, friend_bonus, nearest_enemy_position).
    /// Scans entities within radius 6 and weighs them by relation type.
    fn scan_social_context(
        &self,
        entity: hecs::Entity,
        ecs: &World,
        pos: Position,
    ) -> (f32, f32, Option<Position>) {
        let own_rels = match ecs.get::<&Relationships>(entity) {
            Ok(r) => r.links.clone(),
            Err(_) => return (0.0, 0.0, None),
        };

        let mut threat_score = 0.0f32;
        let mut friend_bonus = 0.0f32;
        let mut nearest_enemy_pos: Option<Position> = None;
        let mut nearest_enemy_dist = i32::MAX;

        for (e, (p, id)) in ecs.query::<(&Position, &Identity)>().iter() {
            if e == entity || id.life_stage == LifeStage::Dead { continue; }
            let dist = (p.x - pos.x).abs() + (p.y - pos.y).abs();
            if dist > 6 { continue; }

            let other_id = entity_to_u64(e);
            if let Some(link) = own_rels.get(&other_id) {
                match link.rel_type {
                    RelationType::Enemy => {
                        let proximity = 1.0 - (dist as f32 / 7.0);
                        threat_score += link.resentment * proximity;
                        if dist < nearest_enemy_dist {
                            nearest_enemy_dist = dist;
                            nearest_enemy_pos = Some(*p);
                        }
                    }
                    RelationType::Friend | RelationType::Family | RelationType::Ally => {
                        friend_bonus += link.sentiment().max(0.0) * 0.5;
                    }
                    _ => {}
                }
            }
        }

        (threat_score.min(3.0), friend_bonus.min(1.0), nearest_enemy_pos)
    }

    fn action_forage(
        &mut self,
        entity: hecs::Entity,
        ecs: &mut World,
        bus: &mut EventBus,
        world_map: &WorldMap,
        pos: Position,
        tick: u64,
    ) {
        if let Some(tile_e) = world_map.get_tile(pos.x, pos.y) {
            let food_available = ecs
                .get::<&TileData>(tile_e)
                .map(|t| t.resources.food)
                .unwrap_or(0.0);

            if food_available > 0.0 {
                let harvest = food_available.min(0.8);
                if let Ok(mut tile) = ecs.get::<&mut TileData>(tile_e) {
                    tile.resources.food -= harvest;
                }
                if let Ok(mut inv) = ecs.get::<&mut Inventory>(entity) {
                    let space = inv.free_space();
                    let added = harvest.min(space);
                    inv.food += added;
                }
                if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
                    needs.hunger = (needs.hunger - harvest * 0.3).max(0.0);
                }
                bus.emit(SimEvent::new(
                    EventKind::ResourceConsumed,
                    tick,
                    serde_json::json!({ "resource": "food", "amount": harvest }),
                ));
            } else {
                self.move_toward_resource(entity, ecs, world_map, pos, "food");
            }
        }
    }

    fn action_seek_water(
        &mut self,
        entity: hecs::Entity,
        ecs: &mut World,
        _bus: &mut EventBus,
        world_map: &WorldMap,
        pos: Position,
        _tick: u64,
    ) {
        let has_water = world_map
            .get_tile(pos.x, pos.y)
            .and_then(|e| ecs.get::<&TileData>(e).ok().map(|t| t.water_access))
            .unwrap_or(false);

        if has_water {
            if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
                needs.thirst = (needs.thirst - 0.6).max(0.0);
            }
        } else {
            self.move_toward_resource(entity, ecs, world_map, pos, "water");
        }
    }

    fn action_rest(
        &mut self,
        entity: hecs::Entity,
        ecs: &mut World,
        _tick: u64,
    ) {
        if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
            needs.sleep = (needs.sleep - 0.3).max(0.0);
        }
        if let Ok(mut health) = ecs.get::<&mut Health>(entity) {
            health.hp = (health.hp + 0.5).min(health.max_hp);
        }
    }

    /// Seek out a nearby avatar to interact with.
    /// Prefers friends and family; skips high-resentment enemies.
    /// Grows the friendship relation on success.
    fn action_socialize(
        &mut self,
        entity: hecs::Entity,
        ecs: &mut World,
        bus: &mut EventBus,
        pos: Position,
        tick: u64,
    ) {
        let own_rels: HashMap<u64, RelationLink> = ecs
            .get::<&Relationships>(entity)
            .map(|r| r.links.clone())
            .unwrap_or_default();

        // Score candidates: friends score higher, hostile enemies are skipped
        let target = ecs
            .query::<(&Position, &Identity)>()
            .iter()
            .filter_map(|(e, (p, id))| {
                if e == entity || id.life_stage == LifeStage::Dead { return None; }
                let dist = (p.x - pos.x).abs() + (p.y - pos.y).abs();
                if dist > 3 { return None; }
                let other_id = entity_to_u64(e);
                let score = if let Some(link) = own_rels.get(&other_id) {
                    if link.rel_type == RelationType::Enemy && link.resentment > 0.4 {
                        return None;
                    }
                    link.sentiment() + 1.0  // [-1,1] → [0,2]
                } else {
                    1.0  // neutral stranger
                };
                Some((e, score))
            })
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|(e, _)| e);

        if let Some(t) = target {
            if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
                needs.social = (needs.social - 0.3).max(0.0);
            }
            relations::strengthen_friendship(ecs, bus, entity, t, FRIEND_GROW, tick);
        }
    }

    /// Move away from a known enemy.
    fn action_flee(
        &mut self,
        entity: hecs::Entity,
        ecs: &mut World,
        world_map: &WorldMap,
        pos: Position,
        enemy_pos: Position,
    ) {
        let dx = (pos.x - enemy_pos.x).signum();
        let dy = (pos.y - enemy_pos.y).signum();
        if let Ok(mut p) = ecs.get::<&mut Position>(entity) {
            p.x = (p.x + dx).clamp(0, world_map.width as i32 - 1);
            p.y = (p.y + dy).clamp(0, world_map.height as i32 - 1);
        }
        if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
            needs.safety = (needs.safety - 0.15).max(0.0);
        }
    }

    fn move_toward_resource(
        &mut self,
        entity: hecs::Entity,
        ecs: &mut World,
        world_map: &WorldMap,
        pos: Position,
        resource: &str,
    ) {
        let mut best_pos: Option<(i32, i32)> = None;
        let mut best_amount = 0.0f32;

        for (nx, ny) in world_map.neighbors(pos.x, pos.y, 5) {
            if let Some(tile_e) = world_map.get_tile(nx, ny) {
                if let Ok(td) = ecs.get::<&TileData>(tile_e) {
                    let amount = match resource {
                        "food"  => td.resources.food,
                        "water" => if td.water_access { 1.0 } else { 0.0 },
                        "wood"  => td.resources.wood,
                        _       => 0.0,
                    };
                    if amount > best_amount {
                        best_amount = amount;
                        best_pos = Some((nx, ny));
                    }
                }
            }
        }

        if let Some((tx, ty)) = best_pos {
            if let Ok(mut p) = ecs.get::<&mut Position>(entity) {
                p.x += (tx - p.x).signum();
                p.y += (ty - p.y).signum();
            }
        } else {
            let dx = self.rng.gen_range(-1..=1i32);
            let dy = self.rng.gen_range(-1..=1i32);
            if let Ok(mut p) = ecs.get::<&mut Position>(entity) {
                p.x = (p.x + dx).clamp(0, world_map.width as i32 - 1);
                p.y = (p.y + dy).clamp(0, world_map.height as i32 - 1);
            }
        }
    }
}
