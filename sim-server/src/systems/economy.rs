use hecs::World;
use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;
use crate::systems::groups::GroupSystem;
use crate::systems::relations::entity_to_u64;

const CRAFT_INTERVAL: u64 = 24;
const TRADE_INTERVAL: u64 = 12;
const POOL_INTERVAL: u64 = 48;
const TRADE_RADIUS: i32 = 4;

pub fn run(
    ecs: &mut World,
    bus: &mut EventBus,
    group_sys: &mut GroupSystem,
    tick: u64,
) {
    if tick % CRAFT_INTERVAL == 0 {
        crafting(ecs, bus, tick);
    }
    if tick % TRADE_INTERVAL == 0 {
        trading(ecs, bus, tick);
    }
    if tick % POOL_INTERVAL == 0 {
        group_pooling(ecs, bus, group_sys, tick);
    }
}

// ── Crafting ──────────────────────────────────────────────────────────

fn crafting(ecs: &mut World, bus: &mut EventBus, tick: u64) {
    let entities: Vec<hecs::Entity> = ecs
        .query::<(&Identity, &Skills, &LodComponent)>()
        .iter()
        .filter_map(|(e, (id, _skills, lod))| {
            if id.life_stage == LifeStage::Dead
                || id.life_stage == LifeStage::Infant
                || id.life_stage == LifeStage::Child
                || lod.level == LodLevel::Frozen
            {
                return None;
            }
            Some(e)
        })
        .collect();

    for entity in entities {
        let inv = match ecs.get::<&Inventory>(entity) {
            Ok(i) => i.clone(),
            Err(_) => continue,
        };
        let crafting_skill = ecs.get::<&Skills>(entity)
            .map(|s| s.crafting)
            .unwrap_or(0.0);

        // Recipe: 2 wood → 1 tool
        if inv.wood >= 2.0 && crafting_skill >= 0.1 {
            if let Ok(mut i) = ecs.get::<&mut Inventory>(entity) {
                i.wood -= 2.0;
                i.tools += 1;
            }
            if let Ok(mut s) = ecs.get::<&mut Skills>(entity) {
                s.crafting = (s.crafting + 0.003).min(1.0);
            }
            bus.emit(SimEvent::new(
                EventKind::ItemCrafted,
                tick,
                serde_json::json!({ "entity": entity_to_u64(entity), "item": "tool" }),
            ));
            continue;
        }

        // Recipe: 2 minerals + 1 tool → 1 weapon
        if inv.minerals >= 2.0 && inv.tools >= 1 && crafting_skill >= 0.2 {
            if let Ok(mut i) = ecs.get::<&mut Inventory>(entity) {
                i.minerals -= 2.0;
                i.tools -= 1;
                i.weapons += 1;
            }
            if let Ok(mut s) = ecs.get::<&mut Skills>(entity) {
                s.crafting = (s.crafting + 0.005).min(1.0);
            }
            bus.emit(SimEvent::new(
                EventKind::ItemCrafted,
                tick,
                serde_json::json!({ "entity": entity_to_u64(entity), "item": "weapon" }),
            ));
        }
    }
}

// ── Barter trading ────────────────────────────────────────────────────

fn trading(ecs: &mut World, bus: &mut EventBus, tick: u64) {
    let traders: Vec<(hecs::Entity, Position)> = ecs
        .query::<(&Identity, &Position, &LodComponent)>()
        .iter()
        .filter_map(|(e, (id, pos, lod))| {
            if id.life_stage == LifeStage::Adult && lod.level != LodLevel::Frozen {
                Some((e, *pos))
            } else {
                None
            }
        })
        .collect();

    let mut paired: std::collections::HashSet<u64> = std::collections::HashSet::new();

    for (a, pos_a) in &traders {
        let aid = entity_to_u64(*a);
        if paired.contains(&aid) { continue; }

        let partner = traders.iter().find_map(|(b, pos_b)| {
            let bid = entity_to_u64(*b);
            if *b == *a || paired.contains(&bid) { return None; }
            let dist = (pos_b.x - pos_a.x).abs() + (pos_b.y - pos_a.y).abs();
            if dist <= TRADE_RADIUS { Some(*b) } else { None }
        });

        let Some(b) = partner else { continue };
        let bid = entity_to_u64(b);
        paired.insert(aid);
        paired.insert(bid);

        execute_trade(ecs, bus, *a, b, tick);
    }
}

fn execute_trade(ecs: &mut World, bus: &mut EventBus, a: hecs::Entity, b: hecs::Entity, tick: u64) {
    let (inv_a, inv_b) = match (ecs.get::<&Inventory>(a), ecs.get::<&Inventory>(b)) {
        (Ok(ia), Ok(ib)) => (ia.clone(), ib.clone()),
        _ => return,
    };

    let mut traded = false;

    // A has excess food, B is hungry
    if inv_a.food > 3.0 && inv_b.food < 1.0 {
        let give = 1.0f32.min(inv_a.food - 2.0);
        if let Ok(mut ia) = ecs.get::<&mut Inventory>(a) { ia.food -= give; }
        if let Ok(mut ib) = ecs.get::<&mut Inventory>(b) { ib.food += give; }
        traded = true;
    }
    // B has excess food, A is hungry
    if inv_b.food > 3.0 && inv_a.food < 1.0 {
        let give = 1.0f32.min(inv_b.food - 2.0);
        if let Ok(mut ib) = ecs.get::<&mut Inventory>(b) { ib.food -= give; }
        if let Ok(mut ia) = ecs.get::<&mut Inventory>(a) { ia.food += give; }
        traded = true;
    }
    // A has wood, B has minerals (swap)
    if inv_a.wood > 3.0 && inv_b.minerals > 2.0 {
        if let Ok(mut ia) = ecs.get::<&mut Inventory>(a) { ia.wood -= 1.0; ia.minerals += 1.0; }
        if let Ok(mut ib) = ecs.get::<&mut Inventory>(b) { ib.minerals -= 1.0; ib.wood += 1.0; }
        traded = true;
    }

    if traded {
        bus.emit(SimEvent::new(
            EventKind::TradeOccurred,
            tick,
            serde_json::json!({ "a": entity_to_u64(a), "b": entity_to_u64(b) }),
        ));
    }
}

// ── Group resource pooling ────────────────────────────────────────────

fn group_pooling(
    ecs: &mut World,
    _bus: &mut EventBus,
    group_sys: &mut GroupSystem,
    _tick: u64,
) {
    for gd in group_sys.groups.values_mut() {
        if gd.members.is_empty() { continue; }

        // Collect surplus food from members with > 2.0
        let mut pool_food = 0.0f32;
        for mid in &gd.members {
            let entity = ecs.query::<&Identity>().iter()
                .find_map(|(e, _)| {
                    if crate::systems::relations::entity_to_u64(e) == *mid { Some(e) } else { None }
                });
            if let Some(e) = entity {
                if let Ok(mut inv) = ecs.get::<&mut Inventory>(e) {
                    if inv.food > 2.0 {
                        let surplus = inv.food - 2.0;
                        inv.food = 2.0;
                        pool_food += surplus;
                    }
                }
            }
        }

        *gd.resources.entry("food".to_string()).or_insert(0.0) += pool_food;

        // Redistribute to hungry members
        let hungry: Vec<u64> = gd.members.iter()
            .filter(|mid| {
                let entity = ecs.query::<&Needs>().iter()
                    .find_map(|(e, needs)| {
                        if crate::systems::relations::entity_to_u64(e) == **mid {
                            if needs.hunger > 0.6 { Some(e) } else { None }
                        } else {
                            None
                        }
                    });
                entity.is_some()
            })
            .copied()
            .collect();

        if hungry.is_empty() { continue; }
        let pool = gd.resources.get("food").copied().unwrap_or(0.0);
        if pool < 0.1 { continue; }

        let share = pool / hungry.len() as f32;
        for mid in &hungry {
            let entity = ecs.query::<&Identity>().iter()
                .find_map(|(e, _)| {
                    if crate::systems::relations::entity_to_u64(e) == *mid { Some(e) } else { None }
                });
            if let Some(e) = entity {
                if let Ok(mut inv) = ecs.get::<&mut Inventory>(e) {
                    inv.food += share;
                }
                if let Ok(mut needs) = ecs.get::<&mut Needs>(e) {
                    needs.hunger = (needs.hunger - 0.3).max(0.0);
                }
            }
        }
        *gd.resources.get_mut("food").unwrap() = 0.0;
    }
}
