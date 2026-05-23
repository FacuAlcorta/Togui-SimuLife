use hecs::World;
use crate::core::config::ResourceConfig;
use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::{TileData, Biome};
use crate::world::climate::ClimateState;

pub fn run(
    ecs: &mut World,
    bus: &mut EventBus,
    climate: &mut ClimateState,
    cfg: &ResourceConfig,
    tick: u64,
) {
    // Advance climate
    if let Some(new_season) = climate.advance(tick) {
        bus.emit(SimEvent::new(
            EventKind::SeasonChanged,
            tick,
            serde_json::json!({ "season": new_season.name() }),
        ));
    }

    let mult = climate.season.regen_multiplier();

    // Regenerate tile resources — only every 10 ticks for performance
    if tick % 10 != 0 {
        return;
    }

    let tiles: Vec<hecs::Entity> = ecs
        .query::<&TileData>()
        .iter()
        .map(|(e, _)| e)
        .collect();

    for entity in tiles {
        if let Ok(mut td) = ecs.get::<&mut TileData>(entity) {
            let max = base_max(&td.biome);
            td.resources.food     = (td.resources.food     + cfg.food_regen_rate    * mult * td.fertility).min(max.0);
            td.resources.water    = (td.resources.water    + cfg.water_regen_rate   * mult).min(max.1);
            td.resources.wood     = (td.resources.wood     + cfg.wood_regen_rate    * mult).min(max.2);
            td.resources.minerals = (td.resources.minerals + cfg.mineral_regen_rate        ).min(max.3);
        }
    }
}

fn base_max(biome: &Biome) -> (f32, f32, f32, f32) {
    // (food, water, wood, minerals)
    match biome {
        Biome::Forest   => (8.0, 4.0, 10.0, 1.0),
        Biome::River    => (10.0, 12.0, 4.0, 0.5),
        Biome::Plains   => (6.0, 2.0, 2.0, 1.0),
        Biome::Mountain => (2.0, 1.0, 3.0, 8.0),
        Biome::Desert   => (1.0, 0.5, 0.5, 5.0),
    }
}
