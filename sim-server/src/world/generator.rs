use noise::{NoiseFn, Perlin, Fbm};
use hecs::World;
use std::collections::HashMap;

use crate::core::config::WorldConfig;
use crate::entities::components::{Biome, Position, TileData, TileResources};

pub struct WorldMap {
    pub width: u32,
    pub height: u32,
    pub tiles: HashMap<(i32, i32), hecs::Entity>,
}

impl WorldMap {
    pub fn get_tile(&self, x: i32, y: i32) -> Option<hecs::Entity> {
        self.tiles.get(&(x, y)).copied()
    }

    pub fn neighbors(&self, x: i32, y: i32, radius: i32) -> Vec<(i32, i32)> {
        let mut result = Vec::new();
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && ny >= 0 && nx < self.width as i32 && ny < self.height as i32 {
                    result.push((nx, ny));
                }
            }
        }
        result
    }
}

fn classify_biome(elevation: f64, moisture: f64) -> Biome {
    if elevation > 0.75 {
        Biome::Mountain
    } else if moisture > 0.65 && elevation > 0.3 {
        Biome::Forest
    } else if moisture > 0.65 {
        Biome::River
    } else if moisture < 0.25 && elevation < 0.5 {
        Biome::Desert
    } else {
        Biome::Plains
    }
}

fn base_resources(biome: Biome, fertility: f32) -> TileResources {
    match biome {
        Biome::Forest => TileResources {
            food: 3.0 * fertility,
            water: 1.0,
            wood: 5.0,
            minerals: 0.2,
        },
        Biome::Mountain => TileResources {
            food: 0.5 * fertility,
            water: 0.3,
            wood: 1.0,
            minerals: 4.0,
        },
        Biome::River => TileResources {
            food: 4.0 * fertility,
            water: 6.0,
            wood: 2.0,
            minerals: 0.3,
        },
        Biome::Plains => TileResources {
            food: 2.5 * fertility,
            water: 0.5,
            wood: 0.5,
            minerals: 0.5,
        },
        Biome::Desert => TileResources {
            food: 0.2 * fertility,
            water: 0.1,
            wood: 0.1,
            minerals: 2.0,
        },
    }
}

pub fn generate(cfg: &WorldConfig, ecs: &mut World) -> WorldMap {
    let elev_noise: Fbm<Perlin> = Fbm::new(cfg.seed as u32);
    let moist_noise: Fbm<Perlin> = Fbm::new((cfg.seed + 1337) as u32);

    let scale = 0.04;
    let mut tiles = HashMap::new();

    for y in 0..cfg.height as i32 {
        for x in 0..cfg.width as i32 {
            let elevation = (elev_noise.get([x as f64 * scale, y as f64 * scale]) + 1.0) / 2.0;
            let moisture = (moist_noise.get([x as f64 * scale, y as f64 * scale]) + 1.0) / 2.0;
            let fertility = ((moisture * (1.0 - (elevation - 0.4).abs())) as f32).max(0.0);

            let biome = classify_biome(elevation, moisture);
            let water_access = matches!(biome, Biome::River | Biome::Forest) || moisture > 0.6;
            let resources = base_resources(biome, fertility);

            let entity = ecs.spawn((
                Position { x, y },
                TileData {
                    biome,
                    elevation: elevation as f32,
                    fertility,
                    water_access,
                    resources,
                },
            ));
            tiles.insert((x, y), entity);
        }
    }

    WorldMap { width: cfg.width, height: cfg.height, tiles }
}
