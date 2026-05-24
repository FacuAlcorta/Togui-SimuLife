use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub fn name(&self) -> &'static str {
        match self {
            Season::Spring => "Spring",
            Season::Summer => "Summer",
            Season::Autumn => "Autumn",
            Season::Winter => "Winter",
        }
    }

    /// Resource regeneration multiplier per season.
    pub fn regen_multiplier(&self) -> f32 {
        match self {
            Season::Spring => 1.4,
            Season::Summer => 1.0,
            Season::Autumn => 0.8,
            Season::Winter => 0.2,
        }
    }

    /// Need accumulation multiplier (winter = faster hunger/thirst).
    pub fn need_multiplier(&self) -> f32 {
        match self {
            Season::Spring => 1.0,
            Season::Summer => 1.1,
            Season::Autumn => 1.0,
            Season::Winter => 1.3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClimateState {
    pub season: Season,
    pub temperature: f32,    // -1.0 (freezing) to 1.0 (hot)
    pub rainfall: f32,       // 0.0 to 1.0
    pub tick_in_season: u64,
    pub ticks_per_season: u64,
}

impl ClimateState {
    pub fn new(ticks_per_season: u64) -> Self {
        Self {
            season: Season::Spring,
            temperature: 0.5,
            rainfall: 0.5,
            tick_in_season: 0,
            ticks_per_season,
        }
    }

    pub fn advance(&mut self, _tick: u64) -> Option<Season> {
        self.tick_in_season += 1;

        // Smooth temperature and rainfall based on season progress
        let progress = self.tick_in_season as f32 / self.ticks_per_season as f32;
        self.temperature = match self.season {
            Season::Spring => 0.3 + progress * 0.4,
            Season::Summer => 0.7 + (progress * std::f32::consts::PI).sin() * 0.2,
            Season::Autumn => 0.7 - progress * 0.5,
            Season::Winter => 0.2 - progress * 0.2,
        };
        self.rainfall = match self.season {
            Season::Spring => 0.6 + (progress * std::f32::consts::TAU).sin() * 0.2,
            Season::Summer => 0.3,
            Season::Autumn => 0.5,
            Season::Winter => 0.4,
        };

        // Season transition
        if self.tick_in_season >= self.ticks_per_season {
            self.tick_in_season = 0;
            self.season = match self.season {
                Season::Spring => Season::Summer,
                Season::Summer => Season::Autumn,
                Season::Autumn => Season::Winter,
                Season::Winter => Season::Spring,
            };
            return Some(self.season);
        }
        None
    }

    #[allow(dead_code)]
    pub fn year(&self, tick: u64) -> u64 {
        tick / (self.ticks_per_season * 4)
    }
}
