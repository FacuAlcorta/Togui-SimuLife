use hecs::World;
use crate::core::config::LodConfig;
use crate::entities::components::*;

/// Promotes/demotes avatars between LOD levels based on activity and health.
pub fn run(ecs: &mut World, _cfg: &LodConfig, tick: u64) {
    if tick % 50 != 0 {
        return; // Only rebalance every 50 ticks
    }

    let entities: Vec<hecs::Entity> = ecs
        .query::<&Identity>()
        .iter()
        .filter_map(|(e, id)| {
            if id.life_stage != LifeStage::Dead { Some(e) } else { None }
        })
        .collect();

    for entity in entities {
        let hp       = ecs.get::<&Health>(entity).map(|h| h.hp).unwrap_or(100.0);
        let max_hp   = ecs.get::<&Health>(entity).map(|h| h.max_hp).unwrap_or(100.0);
        let hunger   = ecs.get::<&Needs>(entity).map(|n| n.hunger).unwrap_or(0.0);
        let thirst   = ecs.get::<&Needs>(entity).map(|n| n.thirst).unwrap_or(0.0);
        let in_group = ecs.get::<&GroupMembership>(entity)
            .map(|g| g.group_id.is_some())
            .unwrap_or(false);

        // Determine desired LOD
        let urgency = hp / max_hp < 0.5 || hunger > 0.7 || thirst > 0.7;
        let active  = in_group || hunger > 0.4;

        let desired_level = if urgency {
            LodLevel::Full
        } else if active {
            LodLevel::Abstract
        } else {
            LodLevel::Frozen
        };

        if let Ok(mut lod) = ecs.get::<&mut LodComponent>(entity) {
            lod.level = desired_level;
        }
    }
}
