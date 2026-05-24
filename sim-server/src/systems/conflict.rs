use hecs::World;
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;
use crate::systems::memory::{MemorySystem};
use crate::systems::relations::{record_attack, entity_to_u64};
use crate::systems::groups::GroupSystem;

const ATTACK_RANGE: i32 = 5;
const ATTACK_PROB: f32 = 0.003;
const BASE_DAMAGE: f32 = 6.0;
const RAID_INTERVAL: u64 = 96;
const RAID_PROB: f32 = 0.05;

pub struct ConflictSystem {
    rng: StdRng,
}

impl ConflictSystem {
    pub fn new(seed: u64) -> Self {
        Self { rng: StdRng::seed_from_u64(seed + 3333) }
    }

    pub fn run(
        &mut self,
        ecs: &mut World,
        bus: &mut EventBus,
        group_sys: &GroupSystem,
        tick: u64,
    ) {
        self.individual_attacks(ecs, bus, group_sys, tick);
        if tick % RAID_INTERVAL == 0 {
            self.group_raids(ecs, bus, group_sys, tick);
        }
    }

    // ── Individual combat ─────────────────────────────────────────────

    fn individual_attacks(
        &mut self,
        ecs: &mut World,
        bus: &mut EventBus,
        _group_sys: &GroupSystem,
        tick: u64,
    ) {
        let candidates: Vec<(hecs::Entity, Position, f32, u64)> = ecs
            .query::<(&Identity, &Personality, &Needs, &Position, &LodComponent)>()
            .iter()
            .filter_map(|(e, (id, pers, needs, pos, lod))| {
                if id.life_stage == LifeStage::Dead
                    || id.life_stage == LifeStage::Infant
                    || id.life_stage == LifeStage::Child
                    || lod.level == LodLevel::Frozen
                {
                    return None;
                }
                let drive = pers.anger_propensity * 0.5
                    + needs.hunger * 0.3
                    + pers.cruelty * 0.2;
                if drive < 0.4 { return None; }
                let gid = ecs.get::<&GroupMembership>(e)
                    .ok()
                    .and_then(|gm| gm.group_id)
                    .unwrap_or(0);
                Some((e, *pos, drive, gid))
            })
            .collect();

        for (attacker, pos, drive, my_group) in &candidates {
            if self.rng.gen::<f32>() > ATTACK_PROB * drive {
                continue;
            }
            if let Some(target) = self.find_target(ecs, *attacker, *pos, *my_group) {
                self.execute_attack(ecs, bus, *attacker, target, tick);
            }
        }
    }

    fn find_target(
        &mut self,
        ecs: &World,
        attacker: hecs::Entity,
        pos: Position,
        my_group: u64,
    ) -> Option<hecs::Entity> {
        let candidates: Vec<hecs::Entity> = ecs
            .query::<(&Identity, &Position, &GroupMembership)>()
            .iter()
            .filter_map(|(e, (id, p, gm))| {
                if e == attacker { return None; }
                if id.life_stage == LifeStage::Dead || id.life_stage == LifeStage::Infant {
                    return None;
                }
                let dist = (p.x - pos.x).abs() + (p.y - pos.y).abs();
                if dist > ATTACK_RANGE { return None; }
                let their_group = gm.group_id.unwrap_or(0);
                // Prefer different group targets
                if their_group != my_group { Some(e) } else { None }
            })
            .collect();

        if candidates.is_empty() { return None; }
        let idx = self.rng.gen_range(0..candidates.len());
        Some(candidates[idx])
    }

    fn execute_attack(
        &mut self,
        ecs: &mut World,
        bus: &mut EventBus,
        attacker: hecs::Entity,
        victim: hecs::Entity,
        tick: u64,
    ) {
        let att_combat = ecs.get::<&Skills>(attacker).map(|s| s.combat).unwrap_or(0.1);
        let vic_combat = ecs.get::<&Skills>(victim).map(|s| s.combat).unwrap_or(0.1);
        let att_tough  = ecs.get::<&PhysicalAttributes>(attacker).map(|a| a.toughness).unwrap_or(0.5);
        let vic_tough  = ecs.get::<&PhysicalAttributes>(victim).map(|a| a.toughness).unwrap_or(0.5);

        let dmg_to_v = BASE_DAMAGE * (0.5 + att_combat) * (1.0 - vic_tough * 0.3)
            * self.rng.gen_range(0.8..1.2);
        let dmg_to_a = BASE_DAMAGE * (0.2 + vic_combat) * (1.0 - att_tough * 0.3)
            * self.rng.gen_range(0.6..1.0);

        // Apply damage
        let victim_died = {
            let Ok(mut h) = ecs.get::<&mut Health>(victim) else { return };
            h.hp = (h.hp - dmg_to_v).max(0.0);
            h.hp <= 0.0
        };
        if let Ok(mut h) = ecs.get::<&mut Health>(attacker) {
            h.hp = (h.hp - dmg_to_a).max(0.0);
        }

        // Skill growth
        if let Ok(mut s) = ecs.get::<&mut Skills>(attacker) {
            s.combat = (s.combat + 0.002).min(1.0);
        }

        // Record in relationships
        record_attack(ecs, attacker, victim);

        // Record in memory
        let att_id = entity_to_u64(attacker);
        let vic_id = entity_to_u64(victim);
        MemorySystem::record(ecs, victim, MemoryKind::Attack, Some(att_id), None, -0.7, 0.8, tick);
        MemorySystem::record(ecs, attacker, MemoryKind::Attack, Some(att_id), Some(vic_id), 0.1, 0.4, tick);

        bus.emit(SimEvent::new(
            EventKind::AttackOccurred,
            tick,
            serde_json::json!({
                "attacker": att_id,
                "victim":   vic_id,
                "damage":   dmg_to_v,
            }),
        ));

        if victim_died {
            // Loot
            let items = {
                let Ok(inv) = ecs.get::<&Inventory>(victim) else { return };
                (*inv).clone()
            };
            if let Ok(mut att_inv) = ecs.get::<&mut Inventory>(attacker) {
                att_inv.food     += items.food;
                att_inv.wood     += items.wood;
                att_inv.minerals += items.minerals;
            }
            // Clear victim inventory
            if let Ok(mut inv) = ecs.get::<&mut Inventory>(victim) {
                *inv = Inventory::new(0.0);
            }

            let vic_pos = ecs.get::<&Position>(victim).map(|p| *p);
            bus.emit(SimEvent::new(
                EventKind::AvatarKilled,
                tick,
                serde_json::json!({
                    "attacker": att_id,
                    "victim":   vic_id,
                    "x": vic_pos.as_ref().map(|p| p.x).unwrap_or(0),
                    "y": vic_pos.as_ref().map(|p| p.y).unwrap_or(0),
                }),
            ));

            // Nearby entities remember the death
            if let Ok(vp) = vic_pos {
                let nearby: Vec<hecs::Entity> = ecs
                    .query::<&Position>()
                    .iter()
                    .filter_map(|(e, p)| {
                        if (p.x - vp.x).abs() + (p.y - vp.y).abs() <= 5 { Some(e) } else { None }
                    })
                    .collect();
                for e in nearby {
                    MemorySystem::record(ecs, e, MemoryKind::Death, Some(att_id), Some(vic_id), -0.4, 0.6, tick);
                }
            }
        }
    }

    // ── Group raids ───────────────────────────────────────────────────

    fn group_raids(
        &mut self,
        ecs: &mut World,
        bus: &mut EventBus,
        group_sys: &GroupSystem,
        tick: u64,
    ) {
        let group_ids: Vec<u64> = group_sys.groups.keys().copied().collect();
        if group_ids.len() < 2 { return; }

        for &aggressor_id in &group_ids {
            let gd = match group_sys.groups.get(&aggressor_id) {
                Some(g) => g,
                None => continue,
            };
            if gd.members.len() < 3 { continue; }

            // Compute average aggressiveness
            let avg_agg: f32 = gd.members.iter()
                .filter_map(|mid| {
                    find_entity_by_raw(ecs, *mid)
                        .and_then(|e| ecs.get::<&Personality>(e).ok().map(|p| p.anger_propensity))
                })
                .sum::<f32>() / gd.members.len() as f32;

            if avg_agg < 0.5 || self.rng.gen::<f32>() > RAID_PROB { continue; }

            // Pick a rival group
            let rivals: Vec<u64> = group_ids.iter().copied().filter(|&id| id != aggressor_id).collect();
            if rivals.is_empty() { continue; }
            let rival_id = rivals[self.rng.gen_range(0..rivals.len())];

            let rival_members = match group_sys.groups.get(&rival_id) {
                Some(g) => g.members.clone(),
                None => continue,
            };
            if rival_members.is_empty() { continue; }

            bus.emit(SimEvent::new(
                EventKind::ConflictStarted,
                tick,
                serde_json::json!({
                    "aggressor": aggressor_id,
                    "defender":  rival_id,
                }),
            ));

            // Skirmish: up to 3 pairs
            let n = 3.min(gd.members.len()).min(rival_members.len());
            let attackers: Vec<u64> = gd.members[..n].to_vec();
            let defenders: Vec<u64> = rival_members[..n].to_vec();

            for (att_raw, def_raw) in attackers.iter().zip(defenders.iter()) {
                let att_e = find_entity_by_raw(ecs, *att_raw);
                let def_e = find_entity_by_raw(ecs, *def_raw);
                if let (Some(a), Some(d)) = (att_e, def_e) {
                    let alive_a = ecs.get::<&Identity>(a).map(|id| id.life_stage != LifeStage::Dead).unwrap_or(false);
                    let alive_d = ecs.get::<&Identity>(d).map(|id| id.life_stage != LifeStage::Dead).unwrap_or(false);
                    if alive_a && alive_d {
                        self.execute_attack(ecs, bus, a, d, tick);
                    }
                }
            }
        }
    }
}

fn find_entity_by_raw(ecs: &World, raw_id: u64) -> Option<hecs::Entity> {
    ecs.query::<&Identity>()
        .iter()
        .find_map(|(e, _)| {
            if entity_to_u64(e) == raw_id { Some(e) } else { None }
        })
}
