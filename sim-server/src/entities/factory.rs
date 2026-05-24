use rand::Rng;
use rand::rngs::StdRng;
use rand::SeedableRng;
use hecs::World;

use crate::entities::components::*;

const PREFIXES: &[&str] = &[
    "Ar", "Bel", "Cal", "Dor", "El", "Fan", "Gor", "Hal",
    "Ira", "Jor", "Kal", "Lor", "Mar", "Nor", "Or", "Par",
    "Ren", "Sol", "Tor", "Ul", "Var", "Wen", "Xal", "Yor", "Zar",
];
const SUFFIXES: &[&str] = &[
    "an", "en", "in", "on", "ar", "er", "ir", "ath",
    "iel", "ael", "oth", "uth", "el", "ur", "im",
];

pub struct AvatarFactory {
    rng: StdRng,
}

impl AvatarFactory {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
        }
    }

    fn random_name(&mut self) -> String {
        let prefix = PREFIXES[self.rng.gen_range(0..PREFIXES.len())];
        let suffix = SUFFIXES[self.rng.gen_range(0..SUFFIXES.len())];
        format!("{}{}", prefix, suffix)
    }

    fn clamp(v: f32) -> f32 {
        v.clamp(0.0, 1.0)
    }

    fn rand_trait(&mut self) -> f32 {
        // Beta-like distribution: most traits cluster around 0.5
        let a: f32 = self.rng.gen();
        let b: f32 = self.rng.gen();
        (a + b) / 2.0
    }

    fn random_personality(&mut self) -> Personality {
        Personality {
            love_propensity: self.rand_trait(),
            hate_propensity: self.rand_trait(),
            envy_propensity: self.rand_trait(),
            cheer_propensity: self.rand_trait(),
            depression_propensity: self.rand_trait(),
            anger_propensity: self.rand_trait(),
            anxiety_propensity: self.rand_trait(),
            stress_vulnerability: self.rand_trait(),
            friendliness: self.rand_trait(),
            politeness: self.rand_trait(),
            gregariousness: self.rand_trait(),
            trust: self.rand_trait(),
            assertiveness: self.rand_trait(),
            altruism: self.rand_trait(),
            cruelty: self.rand_trait(),
            vengeful: self.rand_trait(),
            gratitude: self.rand_trait(),
            dutifulness: self.rand_trait(),
            curiosity: self.rand_trait(),
            imagination: self.rand_trait(),
            abstract_inclined: self.rand_trait(),
            perfectionist: self.rand_trait(),
            bravery: self.rand_trait(),
            confidence: self.rand_trait(),
            humor: self.rand_trait(),
            pride: self.rand_trait(),
            vanity: self.rand_trait(),
            ambition: self.rand_trait(),
            orderliness: self.rand_trait(),
            activity_level: self.rand_trait(),
            excitement_seeking: self.rand_trait(),
            perseverance: self.rand_trait(),
            hopeful: self.rand_trait(),
        }
    }

    fn inherit_trait(&mut self, a: f32, b: f32) -> f32 {
        let w: f32 = self.rng.gen();
        let base = a * w + b * (1.0 - w);
        let mutation: f32 = self.rng.gen_range(-0.08..0.08);
        Self::clamp(base + mutation)
    }

    fn inherit_personality(&mut self, p1: &Personality, p2: &Personality) -> Personality {
        Personality {
            love_propensity: self.inherit_trait(p1.love_propensity, p2.love_propensity),
            hate_propensity: self.inherit_trait(p1.hate_propensity, p2.hate_propensity),
            envy_propensity: self.inherit_trait(p1.envy_propensity, p2.envy_propensity),
            cheer_propensity: self.inherit_trait(p1.cheer_propensity, p2.cheer_propensity),
            depression_propensity: self.inherit_trait(p1.depression_propensity, p2.depression_propensity),
            anger_propensity: self.inherit_trait(p1.anger_propensity, p2.anger_propensity),
            anxiety_propensity: self.inherit_trait(p1.anxiety_propensity, p2.anxiety_propensity),
            stress_vulnerability: self.inherit_trait(p1.stress_vulnerability, p2.stress_vulnerability),
            friendliness: self.inherit_trait(p1.friendliness, p2.friendliness),
            politeness: self.inherit_trait(p1.politeness, p2.politeness),
            gregariousness: self.inherit_trait(p1.gregariousness, p2.gregariousness),
            trust: self.inherit_trait(p1.trust, p2.trust),
            assertiveness: self.inherit_trait(p1.assertiveness, p2.assertiveness),
            altruism: self.inherit_trait(p1.altruism, p2.altruism),
            cruelty: self.inherit_trait(p1.cruelty, p2.cruelty),
            vengeful: self.inherit_trait(p1.vengeful, p2.vengeful),
            gratitude: self.inherit_trait(p1.gratitude, p2.gratitude),
            dutifulness: self.inherit_trait(p1.dutifulness, p2.dutifulness),
            curiosity: self.inherit_trait(p1.curiosity, p2.curiosity),
            imagination: self.inherit_trait(p1.imagination, p2.imagination),
            abstract_inclined: self.inherit_trait(p1.abstract_inclined, p2.abstract_inclined),
            perfectionist: self.inherit_trait(p1.perfectionist, p2.perfectionist),
            bravery: self.inherit_trait(p1.bravery, p2.bravery),
            confidence: self.inherit_trait(p1.confidence, p2.confidence),
            humor: self.inherit_trait(p1.humor, p2.humor),
            pride: self.inherit_trait(p1.pride, p2.pride),
            vanity: self.inherit_trait(p1.vanity, p2.vanity),
            ambition: self.inherit_trait(p1.ambition, p2.ambition),
            orderliness: self.inherit_trait(p1.orderliness, p2.orderliness),
            activity_level: self.inherit_trait(p1.activity_level, p2.activity_level),
            excitement_seeking: self.inherit_trait(p1.excitement_seeking, p2.excitement_seeking),
            perseverance: self.inherit_trait(p1.perseverance, p2.perseverance),
            hopeful: self.inherit_trait(p1.hopeful, p2.hopeful),
        }
    }

    fn random_life_goal(&mut self) -> LifeGoal {
        match self.rng.gen_range(0..10) {
            0 => LifeGoal::MasterASkill,
            1 => LifeGoal::StartAFamily,
            2 => LifeGoal::MakeGreatArt,
            3 => LifeGoal::BecomeLegendaryWarrior,
            4 => LifeGoal::FallInLove,
            5 => LifeGoal::SeeTheWorld,
            6 => LifeGoal::RuleTheWorld,
            7 => LifeGoal::BringPeace,
            8 => LifeGoal::CraftGreatItem,
            _ => LifeGoal::MaintainFamilyLegacy,
        }
    }

    /// Create a random adult avatar at (x, y).
    pub fn spawn_random(&mut self, world: &mut World, x: i32, y: i32) -> hecs::Entity {
        let name = self.random_name();
        let sex = if self.rng.gen_bool(0.5) { Sex::Male } else { Sex::Female };
        let age: f32 = self.rng.gen_range(16.0..40.0);
        let personality = self.random_personality();
        let life_goal = self.random_life_goal();

        let skills = Skills {
            hunting: self.rng.gen_range(0.05..0.4),
            farming: self.rng.gen_range(0.05..0.4),
            crafting: self.rng.gen_range(0.0..0.3),
            combat: self.rng.gen_range(0.05..0.3),
            ..Default::default()
        };
        let e = world.spawn((
            Identity { name, age, life_stage: LifeStage::Adult, sex, generation: 0 },
            Position { x, y },
            Health::default(),
            Needs::default(),
            PhysicalAttributes::default(),
            MentalAttributes::default(),
            personality,
            Values::default(),
            Goal { life_goal, current_action: None },
            skills,
            Inventory::new(20.0),
            Memory::default(),
            Relationships::default(),
            Beliefs::default(),
            GroupMembership::default(),
        ));
        world.insert_one(e, Genetics::default()).unwrap();
        world.insert_one(e, LodComponent { level: LodLevel::Full, last_full_update: 0 }).unwrap();
        e
    }

    /// Create a child from two parents.
    pub fn spawn_child(
        &mut self,
        world: &mut World,
        parent_a_id: u64,
        parent_b_id: u64,
        p1_pers: &Personality,
        p2_pers: &Personality,
        x: i32,
        y: i32,
        generation: u32,
    ) -> hecs::Entity {
        let name = self.random_name();
        let sex = if self.rng.gen_bool(0.5) { Sex::Male } else { Sex::Female };
        let personality = self.inherit_personality(p1_pers, p2_pers);
        let life_goal = self.random_life_goal();

        let e = world.spawn((
            Identity { name, age: 0.0, life_stage: LifeStage::Infant, sex, generation },
            Position { x, y },
            Health::default(),
            Needs { hunger: 0.1, thirst: 0.1, ..Default::default() },
            PhysicalAttributes::default(),
            MentalAttributes::default(),
            personality,
            Values::default(),
            Goal { life_goal, current_action: None },
            Skills::default(),
            Inventory::new(5.0),
            Memory::default(),
            Relationships::default(),
            Beliefs::default(),
            GroupMembership::default(),
        ));
        world.insert_one(e, Genetics { parent_a: Some(parent_a_id), parent_b: Some(parent_b_id), generation }).unwrap();
        world.insert_one(e, LodComponent { level: LodLevel::Full, last_full_update: 0 }).unwrap();
        e
    }
}
