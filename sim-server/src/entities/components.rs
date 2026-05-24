use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ─────────────────────────────────────────────
//  WORLD COMPONENTS
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Biome {
    Mountain,
    Forest,
    River,
    Plains,
    Desert,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TileData {
    pub biome: Biome,
    pub elevation: f32,
    pub fertility: f32,
    pub water_access: bool,
    pub resources: TileResources,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TileResources {
    pub food: f32,
    pub water: f32,
    pub wood: f32,
    pub minerals: f32,
}

// ─────────────────────────────────────────────
//  AVATAR IDENTITY & LIFECYCLE
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeStage {
    Infant,
    Child,
    Adolescent,
    Adult,
    Elder,
    Dead,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub name: String,
    pub age: f32,
    pub life_stage: LifeStage,
    pub sex: Sex,
    pub generation: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sex {
    Male,
    Female,
}

// ─────────────────────────────────────────────
//  ATTRIBUTES
// ─────────────────────────────────────────────

/// Physical attributes (body).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhysicalAttributes {
    pub strength: f32,
    pub agility: f32,
    pub toughness: f32,
    pub endurance: f32,
    pub recuperation: f32,
    pub disease_resistance: f32,
}

impl Default for PhysicalAttributes {
    fn default() -> Self {
        Self {
            strength: 0.5,
            agility: 0.5,
            toughness: 0.5,
            endurance: 0.5,
            recuperation: 0.5,
            disease_resistance: 0.5,
        }
    }
}

/// Mental attributes (soul).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MentalAttributes {
    pub analytical_ability: f32,
    pub focus: f32,
    pub willpower: f32,
    pub creativity: f32,
    pub intuition: f32,
    pub memory: f32,
    pub language_ability: f32,
    pub spatial_sense: f32,
    pub musicality: f32,
    pub kinesthetic_sense: f32,
    pub empathy: f32,
    pub social_awareness: f32,
}

impl Default for MentalAttributes {
    fn default() -> Self {
        Self {
            analytical_ability: 0.5,
            focus: 0.5,
            willpower: 0.5,
            creativity: 0.5,
            intuition: 0.5,
            memory: 0.5,
            language_ability: 0.5,
            spatial_sense: 0.5,
            musicality: 0.5,
            kinesthetic_sense: 0.5,
            empathy: 0.5,
            social_awareness: 0.5,
        }
    }
}

// ─────────────────────────────────────────────
//  PERSONALITY FACETS  (0.0 – 1.0)
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Personality {
    // Emotional
    pub love_propensity: f32,
    pub hate_propensity: f32,
    pub envy_propensity: f32,
    pub cheer_propensity: f32,
    pub depression_propensity: f32,
    pub anger_propensity: f32,
    pub anxiety_propensity: f32,
    pub stress_vulnerability: f32,
    // Social
    pub friendliness: f32,
    pub politeness: f32,
    pub gregariousness: f32,
    pub trust: f32,
    pub assertiveness: f32,
    // Moral
    pub altruism: f32,
    pub cruelty: f32,
    pub vengeful: f32,
    pub gratitude: f32,
    pub dutifulness: f32,
    // Cognitive
    pub curiosity: f32,
    pub imagination: f32,
    pub abstract_inclined: f32,
    pub perfectionist: f32,
    // Temperament
    pub bravery: f32,
    pub confidence: f32,
    pub humor: f32,
    pub pride: f32,
    pub vanity: f32,
    pub ambition: f32,
    // Behavior
    pub orderliness: f32,
    pub activity_level: f32,
    pub excitement_seeking: f32,
    pub perseverance: f32,
    pub hopeful: f32,
}

impl Default for Personality {
    fn default() -> Self {
        Self {
            love_propensity: 0.5,
            hate_propensity: 0.5,
            envy_propensity: 0.5,
            cheer_propensity: 0.5,
            depression_propensity: 0.5,
            anger_propensity: 0.5,
            anxiety_propensity: 0.5,
            stress_vulnerability: 0.5,
            friendliness: 0.5,
            politeness: 0.5,
            gregariousness: 0.5,
            trust: 0.5,
            assertiveness: 0.5,
            altruism: 0.5,
            cruelty: 0.5,
            vengeful: 0.5,
            gratitude: 0.5,
            dutifulness: 0.5,
            curiosity: 0.5,
            imagination: 0.5,
            abstract_inclined: 0.5,
            perfectionist: 0.5,
            bravery: 0.5,
            confidence: 0.5,
            humor: 0.5,
            pride: 0.5,
            vanity: 0.5,
            ambition: 0.5,
            orderliness: 0.5,
            activity_level: 0.5,
            excitement_seeking: 0.5,
            perseverance: 0.5,
            hopeful: 0.5,
        }
    }
}

// ─────────────────────────────────────────────
//  VALUES / BELIEFS
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Values {
    pub law: f32,
    pub loyalty: f32,
    pub family: f32,
    pub friendship: f32,
    pub power: f32,
    pub truth: f32,
    pub cunning: f32,
    pub eloquence: f32,
    pub fairness: f32,
    pub tradition: f32,
    pub artwork: f32,
    pub cooperation: f32,
    pub independence: f32,
    pub stoicism: f32,
    pub tranquility: f32,
    pub harmony: f32,
    pub merriment: f32,
    pub craftsmanship: f32,
    pub martial_prowess: f32,
    pub skill: f32,
    pub hard_work: f32,
    pub sacrifice: f32,
    pub competition: f32,
    pub perseverance: f32,
    pub leisure_time: f32,
    pub commerce: f32,
    pub romance: f32,
    pub nature: f32,
    pub peace: f32,
    pub knowledge: f32,
}

// ─────────────────────────────────────────────
//  LIFE GOALS
// ─────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeGoal {
    MasterASkill,
    StartAFamily,
    MakeGreatArt,
    BecomeLegendaryWarrior,
    FallInLove,
    SeeTheWorld,
    RuleTheWorld,
    BringPeace,
    CraftGreatItem,
    MaintainFamilyLegacy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goal {
    pub life_goal: LifeGoal,
    pub current_action: Option<String>,
}

// ─────────────────────────────────────────────
//  NEEDS
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Needs {
    pub hunger: f32,
    pub thirst: f32,
    pub sleep: f32,
    pub safety: f32,
    pub social: f32,
    pub purpose: f32,
}

impl Needs {
    #[allow(dead_code)]
    pub fn most_urgent(&self) -> &'static str {
        let vals = [
            ("hunger", self.hunger),
            ("thirst", self.thirst),
            ("sleep", self.sleep),
            ("safety", self.safety),
            ("social", self.social),
            ("purpose", self.purpose),
        ];
        vals.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap().0
    }
}

// ─────────────────────────────────────────────
//  HEALTH
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Health {
    pub hp: f32,
    pub max_hp: f32,
    pub stamina: f32,
    pub stress: f32,
}

impl Default for Health {
    fn default() -> Self {
        Self {
            hp: 100.0,
            max_hp: 100.0,
            stamina: 100.0,
            stress: 0.0,
        }
    }
}

// ─────────────────────────────────────────────
//  SKILLS
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Skills {
    pub hunting: f32,
    pub farming: f32,
    pub crafting: f32,
    pub combat: f32,
    pub leadership: f32,
    pub medicine: f32,
    pub trading: f32,
    pub teaching: f32,
    pub construction: f32,
    pub mining: f32,
    pub cooking: f32,
    pub herbalism: f32,
    pub diplomacy: f32,
    pub stealth: f32,
    pub storytelling: f32,
    pub ritual: f32,
}

// ─────────────────────────────────────────────
//  INVENTORY
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Inventory {
    pub food: f32,
    pub water: f32,
    pub wood: f32,
    pub minerals: f32,
    pub tools: u32,
    pub weapons: u32,
    pub capacity: f32,
}

impl Inventory {
    pub fn new(capacity: f32) -> Self {
        Self {
            capacity,
            ..Default::default()
        }
    }

    pub fn total_weight(&self) -> f32 {
        self.food + self.water + self.wood + self.minerals
    }

    pub fn free_space(&self) -> f32 {
        (self.capacity - self.total_weight()).max(0.0)
    }
}

// ─────────────────────────────────────────────
//  MEMORY
// ─────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryKind {
    Attack,
    Murder,
    Rescue,
    Betrayal,
    Gift,
    Trade,
    Alliance,
    Birth,
    Death,
    Ritual,
    Trauma,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub kind: MemoryKind,
    pub actor_id: Option<u64>,
    pub target_id: Option<u64>,
    pub emotional_impact: f32,  // -1.0 to 1.0
    pub importance: f32,        // 0.0 to 1.0
    pub tick: u64,
    pub decay: f32,             // 0.0 to 1.0; removed at 1.0
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Memory {
    pub short_term: Vec<MemoryEntry>,  // max 8
    pub long_term: Vec<MemoryEntry>,   // max 8, permanent until overwritten
}

impl Memory {
    pub fn add_short_term(&mut self, entry: MemoryEntry) {
        self.short_term.push(entry);
        if self.short_term.len() > 8 {
            // Drop the least important
            self.short_term.sort_by(|a, b| a.importance.partial_cmp(&b.importance).unwrap());
            self.short_term.remove(0);
        }
    }

    pub fn promote_to_long_term(&mut self) {
        for entry in self.short_term.drain(..) {
            if self.long_term.len() < 8 {
                self.long_term.push(entry);
            } else {
                // Replace least important long-term memory
                if let Some(weakest) = self.long_term.iter()
                    .enumerate()
                    .min_by(|a, b| a.1.importance.partial_cmp(&b.1.importance).unwrap())
                    .map(|(i, _)| i)
                {
                    if entry.importance > self.long_term[weakest].importance {
                        self.long_term[weakest] = entry;
                    }
                }
            }
        }
    }

    #[allow(dead_code)]
    pub fn reputation_of(&self, target_id: u64) -> f32 {
        let mut total = 0.0f32;
        for e in self.short_term.iter().chain(self.long_term.iter()) {
            if e.actor_id == Some(target_id) || e.target_id == Some(target_id) {
                total += e.emotional_impact * (1.0 - e.decay);
            }
        }
        total.clamp(-1.0, 1.0)
    }
}

// ─────────────────────────────────────────────
//  RELATIONSHIPS
// ─────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationType {
    Friend,
    Rival,
    Family,
    Partner,
    Leader,
    Subordinate,
    Ally,
    Enemy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationLink {
    pub rel_type: RelationType,
    pub intensity: f32,
    pub trust: f32,
    pub resentment: f32,
    pub respect: f32,
    pub attraction: f32,
}

impl RelationLink {
    pub fn new_friend() -> Self {
        Self {
            rel_type: RelationType::Friend,
            intensity: 0.3,
            trust: 0.3,
            resentment: 0.0,
            respect: 0.3,
            attraction: 0.0,
        }
    }

    pub fn new_family() -> Self {
        Self {
            rel_type: RelationType::Family,
            intensity: 0.8,
            trust: 0.9,
            resentment: 0.0,
            respect: 0.7,
            attraction: 0.0,
        }
    }

    pub fn sentiment(&self) -> f32 {
        self.trust - self.resentment
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Relationships {
    pub links: HashMap<u64, RelationLink>,
}

// ─────────────────────────────────────────────
//  BELIEFS (culture)
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Beliefs {
    pub values: HashMap<String, f32>,
    pub rituals: Vec<String>,
}

impl Beliefs {
    pub fn dominant(&self) -> Option<&str> {
        self.values.iter()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(k, _)| k.as_str())
    }
}

// ─────────────────────────────────────────────
//  GROUP
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GroupMembership {
    pub group_id: Option<u64>,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupData {
    pub id: u64,
    pub name: String,
    pub leader_id: Option<u64>,
    pub members: Vec<u64>,
    pub territory: Vec<(i32, i32)>,
    pub resources: HashMap<String, f32>,
    pub culture_tags: Vec<String>,
    pub founded_tick: u64,
    pub at_war_with: Vec<u64>,
}

// ─────────────────────────────────────────────
//  LOD (Level of Detail)
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LodLevel {
    Full,
    Abstract,
    Frozen,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct LodComponent {
    pub level: LodLevel,
    pub last_full_update: u64,
}

// ─────────────────────────────────────────────
//  GENETICS
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Genetics {
    pub parent_a: Option<u64>,
    pub parent_b: Option<u64>,
    pub generation: u32,
}
