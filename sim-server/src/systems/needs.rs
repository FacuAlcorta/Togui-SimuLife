use hecs::World;
use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;
use crate::world::climate::ClimateState;
use crate::world::generator::WorldMap;

const HUNGER_RATE: f32 = 0.002;
const THIRST_RATE: f32 = 0.003;
const SLEEP_RATE: f32 = 0.002;
const SAFETY_RATE: f32 = 0.0005;
const SOCIAL_RATE: f32 = 0.001;
const PURPOSE_RATE: f32 = 0.0005;
const CRITICAL: f32 = 0.90;
const HP_DAMAGE_HUNGER: f32 = 0.15;
const HP_DAMAGE_THIRST: f32 = 0.22;

pub fn run(
    ecs: &mut World,
    bus: &mut EventBus,
    world_map: &WorldMap,
    climate: &ClimateState,
    tick: u64,
) {
    let need_mult = climate.season.need_multiplier();

    // Collect entities to process (avoid borrow issues)
    let entities: Vec<hecs::Entity> = ecs
        .query::<(&Identity, &LodComponent)>()
        .iter()
        .filter_map(|(e, (id, lod))| {
            if id.life_stage == LifeStage::Dead {
                return None;
            }
            // ABSTRACT: update every 10 ticks; FROZEN: every 100 ticks
            let should_update = match lod.level {
                LodLevel::Full => true,
                LodLevel::Abstract => tick % 10 == 0,
                LodLevel::Frozen => tick % 100 == 0,
            };
            if should_update { Some(e) } else { None }
        })
        .collect();

    for entity in entities {
        // --- Accumulate needs ---
        if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
            needs.hunger = (needs.hunger + HUNGER_RATE * need_mult).min(1.0);
            needs.thirst = (needs.thirst + THIRST_RATE * need_mult).min(1.0);
            needs.sleep = (needs.sleep + SLEEP_RATE).min(1.0);
            needs.safety = (needs.safety + SAFETY_RATE).min(1.0);
            needs.social = (needs.social + SOCIAL_RATE).min(1.0);
            needs.purpose = (needs.purpose + PURPOSE_RATE).min(1.0);
        }

        // --- Apply critical damage ---
        let (hunger, thirst) = {
            let needs = ecs.get::<&Needs>(entity).unwrap();
            (needs.hunger, needs.thirst)
        };

        if let Ok(mut health) = ecs.get::<&mut Health>(entity) {
            if hunger >= CRITICAL {
                health.hp -= HP_DAMAGE_HUNGER;
                bus.emit(SimEvent::new(
                    EventKind::HungerCritical,
                    tick,
                    serde_json::json!({ "entity": format!("{:?}", entity) }),
                ));
            }
            if thirst >= CRITICAL {
                health.hp -= HP_DAMAGE_THIRST;
                bus.emit(SimEvent::new(
                    EventKind::ThirstCritical,
                    tick,
                    serde_json::json!({ "entity": format!("{:?}", entity) }),
                ));
            }
            // HP recovery when well-fed
            if hunger < 0.3 && thirst < 0.3 && health.hp < health.max_hp {
                health.hp = (health.hp + 0.2).min(health.max_hp);
            }
        }

        // --- Auto-consume food from inventory ---
        let hunger = ecs.get::<&Needs>(entity).map(|n| n.hunger).unwrap_or(0.0);
        if hunger > 0.5 {
            if let Ok(mut inv) = ecs.get::<&mut Inventory>(entity) {
                if inv.food > 0.0 {
                    let consumed = inv.food.min(0.5);
                    inv.food -= consumed;
                    if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
                        needs.hunger = (needs.hunger - consumed * 0.6).max(0.0);
                    }
                    bus.emit(SimEvent::new(
                        EventKind::ResourceConsumed,
                        tick,
                        serde_json::json!({ "resource": "food", "amount": consumed }),
                    ));
                }
            }
        }

        // --- Drink from tile water ---
        let thirst = ecs.get::<&Needs>(entity).map(|n| n.thirst).unwrap_or(0.0);
        if thirst > 0.4 {
            let pos = ecs.get::<&Position>(entity).map(|p| (p.x, p.y));
            if let Ok((x, y)) = pos {
                if let Some(tile_e) = world_map.get_tile(x, y) {
                    let has_water = ecs
                        .get::<&TileData>(tile_e)
                        .map(|t| t.water_access)
                        .unwrap_or(false);
                    if has_water {
                        if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
                            needs.thirst = (needs.thirst - 0.5).max(0.0);
                        }
                    }
                }
            }
        }

        // --- Night sleep recovery ---
        let hour_of_day = (tick % 1200) / 50; // 1 day = 1200 ticks, 50 ticks/hour
        if hour_of_day < 8 {
            let sleep = ecs.get::<&Needs>(entity).map(|n| n.sleep).unwrap_or(0.0);
            if sleep > 0.5 {
                if let Ok(mut needs) = ecs.get::<&mut Needs>(entity) {
                    needs.sleep = (needs.sleep - 0.3).max(0.0);
                }
            }
        }
    }
}
