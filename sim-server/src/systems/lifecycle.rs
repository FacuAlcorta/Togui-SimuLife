use hecs::World;
use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;

// 1 year = 1200 ticks/day × 360 days = 432_000 ticks
// Simplified: 1 year = 8_640 ticks (24 ticks/hour × 360 days)
const TICKS_PER_YEAR: f32 = 8_640.0;
const MAX_AGE: f32 = 75.0;

fn age_to_stage(age: f32) -> LifeStage {
    match age as u32 {
        0..=1   => LifeStage::Infant,
        2..=9   => LifeStage::Child,
        10..=15 => LifeStage::Adolescent,
        16..=59 => LifeStage::Adult,
        60..=74 => LifeStage::Elder,
        _       => LifeStage::Dead,
    }
}

pub fn run(ecs: &mut World, bus: &mut EventBus, tick: u64) {
    let entities: Vec<hecs::Entity> = ecs
        .query::<&Identity>()
        .iter()
        .map(|(e, _)| e)
        .collect();

    let mut to_kill: Vec<(hecs::Entity, &'static str)> = Vec::new();

    for entity in entities {
        let dead = {
            let Ok(id) = ecs.get::<&Identity>(entity) else { continue };
            id.life_stage == LifeStage::Dead
        };
        if dead { continue; }

        // Age
        {
            let Ok(mut id) = ecs.get::<&mut Identity>(entity) else { continue };
            id.age += 1.0 / TICKS_PER_YEAR;
            let new_stage = age_to_stage(id.age);
            if new_stage != id.life_stage {
                id.life_stage = new_stage;
                bus.emit(SimEvent::new(
                    EventKind::AvatarAged,
                    tick,
                    serde_json::json!({
                        "entity": format!("{:?}", entity),
                        "stage": format!("{:?}", new_stage)
                    }),
                ));
            }
        }

        // Check death conditions
        let hp = ecs.get::<&Health>(entity).map(|h| h.hp).unwrap_or(100.0);
        let age = ecs.get::<&Identity>(entity).map(|id| id.age).unwrap_or(0.0);

        if hp <= 0.0 {
            to_kill.push((entity, "injury_or_starvation"));
        } else if age >= MAX_AGE {
            to_kill.push((entity, "old_age"));
        }
    }

    for (entity, cause) in to_kill {
        if let Ok(mut id) = ecs.get::<&mut Identity>(entity) {
            id.life_stage = LifeStage::Dead;
        }
        let name = ecs.get::<&Identity>(entity)
            .map(|id| id.name.clone())
            .unwrap_or_default();
        let (px, py) = ecs.get::<&Position>(entity)
            .map(|p| (p.x, p.y))
            .unwrap_or((0, 0));
        bus.emit(SimEvent::new(
            EventKind::AvatarDied,
            tick,
            serde_json::json!({
                "entity": format!("{:?}", entity),
                "name": name,
                "cause": cause,
                "x": px,
                "y": py,
            }),
        ));
    }
}
