use hecs::World;
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::collections::{HashMap, HashSet};

use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;
use crate::systems::relations::entity_to_u64;

const MIN_GROUP_SIZE: usize = 3;
const FORM_RADIUS: i32 = 5;
const CHECK_INTERVAL: u64 = 48;

static GROUP_NAMES_A: &[&str] = &[
    "Iron","Stone","River","Shadow","Sun","Moon","Storm","Ember","Frost","Thorn",
    "Silver","Golden","Crimson","Ancient","Silent","Wild","Swift","Dark","Bright","Hollow",
];
static GROUP_NAMES_B: &[&str] = &[
    "Claw","Peak","Fang","Tribe","Band","Clan","Circle","Spire","Hold","Pact",
    "Root","Wing","Mark","Path","Reach","Hand","Voice","Eye","Heart","Blood",
];

pub struct GroupSystem {
    rng: StdRng,
    next_group_id: u64,
    /// group_id → GroupData stored outside ECS for simplicity
    pub groups: HashMap<u64, GroupData>,
}

impl GroupSystem {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed + 111),
            next_group_id: 1,
            groups: HashMap::new(),
        }
    }

    pub fn run(&mut self, ecs: &mut World, bus: &mut EventBus, tick: u64) {
        if tick % CHECK_INTERVAL != 0 {
            return;
        }
        self.try_form_groups(ecs, bus, tick);
        self.update_leadership(ecs);
        self.update_territory(ecs);
        self.dissolve_small_groups(ecs, bus, tick);
    }

    fn try_form_groups(&mut self, ecs: &mut World, bus: &mut EventBus, tick: u64) {
        let ungrouped: Vec<(hecs::Entity, Position)> = ecs
            .query::<(&Identity, &GroupMembership, &Position)>()
            .iter()
            .filter_map(|(e, (id, gm, pos))| {
                if id.life_stage == LifeStage::Adult && gm.group_id.is_none() {
                    Some((e, *pos))
                } else {
                    None
                }
            })
            .collect();

        let mut visited: HashSet<u64> = HashSet::new();

        for (entity, pos) in &ungrouped {
            let eid = entity_to_u64(*entity);
            if visited.contains(&eid) { continue; }

            let cluster: Vec<hecs::Entity> = ungrouped.iter()
                .filter_map(|(e, p)| {
                    let id = entity_to_u64(*e);
                    if visited.contains(&id) { return None; }
                    let dist = (p.x - pos.x).abs() + (p.y - pos.y).abs();
                    if dist <= FORM_RADIUS { Some(*e) } else { None }
                })
                .collect();

            if cluster.len() >= MIN_GROUP_SIZE {
                let group_id = self.next_group_id;
                self.next_group_id += 1;
                self.form_group(ecs, bus, group_id, &cluster, tick);
                for e in &cluster {
                    visited.insert(entity_to_u64(*e));
                }
            }
        }
    }

    fn form_group(
        &mut self,
        ecs: &mut World,
        bus: &mut EventBus,
        group_id: u64,
        members: &[hecs::Entity],
        tick: u64,
    ) {
        let name = format!(
            "{} {}",
            GROUP_NAMES_A[self.rng.gen_range(0..GROUP_NAMES_A.len())],
            GROUP_NAMES_B[self.rng.gen_range(0..GROUP_NAMES_B.len())]
        );

        let member_ids: Vec<u64> = members.iter().map(|e| entity_to_u64(*e)).collect();
        let leader_id = self.elect_leader(ecs, members);

        // Assign membership
        for entity in members {
            if let Ok(mut gm) = ecs.get::<&mut GroupMembership>(*entity) {
                gm.group_id = Some(group_id);
                gm.role = if Some(entity_to_u64(*entity)) == leader_id {
                    "leader".to_string()
                } else {
                    "member".to_string()
                };
            }
        }

        let gd = GroupData {
            id: group_id,
            name: name.clone(),
            leader_id,
            members: member_ids.clone(),
            territory: vec![],
            resources: HashMap::new(),
            culture_tags: vec![],
            founded_tick: tick,
            at_war_with: vec![],
        };
        self.groups.insert(group_id, gd);

        bus.emit(SimEvent::new(
            EventKind::GroupFormed,
            tick,
            serde_json::json!({
                "group_id": group_id,
                "name":     name,
                "size":     member_ids.len(),
                "leader":   leader_id,
            }),
        ));
    }

    fn elect_leader(&mut self, ecs: &World, members: &[hecs::Entity]) -> Option<u64> {
        members.iter()
            .max_by(|a, b| {
                let score_a = leader_score(ecs, **a);
                let score_b = leader_score(ecs, **b);
                score_a.partial_cmp(&score_b).unwrap()
            })
            .map(|e| entity_to_u64(*e))
    }

    fn update_leadership(&mut self, ecs: &mut World) {
        for gd in self.groups.values_mut() {
            // Check if current leader is still alive and in group
            let leader_valid = gd.leader_id.map(|lid| {
                gd.members.contains(&lid)
            }).unwrap_or(false);

            if !leader_valid {
                // Find new leader from living members
                let new_leader = gd.members.iter()
                    .filter_map(|mid| {
                        find_entity_by_id(ecs, *mid).map(|e| (*mid, leader_score(ecs, e)))
                    })
                    .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                    .map(|(id, _)| id);
                gd.leader_id = new_leader;

                // Update role
                if let Some(lid) = new_leader {
                    if let Some(e) = find_entity_by_id(ecs, lid) {
                        if let Ok(mut gm) = ecs.get::<&mut GroupMembership>(e) {
                            gm.role = "leader".to_string();
                        }
                    }
                }
            }
        }
    }

    fn update_territory(&mut self, ecs: &World) {
        for gd in self.groups.values_mut() {
            let mut territory: HashSet<(i32, i32)> = HashSet::new();
            for mid in &gd.members {
                if let Some(e) = find_entity_by_id(ecs, *mid) {
                    if let Ok(pos) = ecs.get::<&Position>(e) {
                        for dy in -3..=3i32 {
                            for dx in -3..=3i32 {
                                territory.insert((pos.x + dx, pos.y + dy));
                            }
                        }
                    }
                }
            }
            gd.territory = territory.into_iter().collect();
        }
    }

    fn dissolve_small_groups(&mut self, ecs: &mut World, bus: &mut EventBus, tick: u64) {
        let to_dissolve: Vec<u64> = self.groups.iter()
            .filter_map(|(id, gd)| {
                // Remove dead members
                let alive_count = gd.members.iter()
                    .filter(|mid| {
                        find_entity_by_id(ecs, **mid)
                            .map(|e| {
                                ecs.get::<&Identity>(e)
                                    .map(|id| id.life_stage != LifeStage::Dead)
                                    .unwrap_or(false)
                            })
                            .unwrap_or(false)
                    })
                    .count();
                if alive_count < 2 { Some(*id) } else { None }
            })
            .collect();

        for group_id in to_dissolve {
            if let Some(gd) = self.groups.remove(&group_id) {
                for mid in &gd.members {
                    if let Some(e) = find_entity_by_id(ecs, *mid) {
                        if let Ok(mut gm) = ecs.get::<&mut GroupMembership>(e) {
                            gm.group_id = None;
                            gm.role = "none".to_string();
                        }
                    }
                }
                bus.emit(SimEvent::new(
                    EventKind::GroupDissolved,
                    tick,
                    serde_json::json!({ "group_id": group_id }),
                ));
            }
        }

        // Remove dead members from surviving groups
        for gd in self.groups.values_mut() {
            gd.members.retain(|mid| {
                find_entity_by_id(ecs, *mid)
                    .map(|e| {
                        ecs.get::<&Identity>(e)
                            .map(|id| id.life_stage != LifeStage::Dead)
                            .unwrap_or(false)
                    })
                    .unwrap_or(false)
            });
        }
    }
}

fn leader_score(ecs: &World, entity: hecs::Entity) -> f32 {
    let ambition  = ecs.get::<&Personality>(entity).map(|p| p.ambition).unwrap_or(0.5);
    let leadership = ecs.get::<&Skills>(entity).map(|s| s.leadership).unwrap_or(0.0);
    ambition * 0.6 + leadership * 0.4
}

fn find_entity_by_id(ecs: &World, raw_id: u64) -> Option<hecs::Entity> {
    ecs.query::<&Identity>()
        .iter()
        .find_map(|(e, _)| if entity_to_u64(e) == raw_id { Some(e) } else { None })
}
