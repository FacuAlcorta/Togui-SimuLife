use hecs::World;
use crate::core::events::{EventBus, EventKind, SimEvent};
use crate::entities::components::*;

#[allow(dead_code)]
const FRIENDSHIP_GROW: f32 = 0.03;
const RESENTMENT_GROW: f32 = 0.05;
const DECAY_RATE: f32 = 0.0002;

pub fn run(ecs: &mut World, _bus: &mut EventBus, tick: u64) {
    // Decay all relationships slightly each tick
    if tick % 20 != 0 {
        return;
    }

    let entities: Vec<hecs::Entity> = ecs
        .query::<(&Identity, &Relationships)>()
        .iter()
        .filter_map(|(e, (id, _))| {
            if id.life_stage != LifeStage::Dead { Some(e) } else { None }
        })
        .collect();

    for entity in entities {
        if let Ok(mut rels) = ecs.get::<&mut Relationships>(entity) {
            for link in rels.links.values_mut() {
                // Intensity decays slowly without interaction
                link.intensity = (link.intensity - DECAY_RATE).max(0.0);
                // Trust decays a tiny bit
                link.trust = (link.trust - DECAY_RATE * 0.5).max(0.0);
                // Resentment fades with time
                link.resentment = (link.resentment - DECAY_RATE * 0.3).max(0.0);
            }
            // Remove dead links
            rels.links.retain(|_, link| link.intensity > 0.01);
        }
    }
}

/// Form or strengthen a friendship between two avatars.
pub fn strengthen_friendship(
    ecs: &mut World,
    bus: &mut EventBus,
    a: hecs::Entity,
    b: hecs::Entity,
    amount: f32,
    tick: u64,
) {
    let b_id = entity_to_u64(b);
    let a_id = entity_to_u64(a);

    if let Ok(mut rels_a) = ecs.get::<&mut Relationships>(a) {
        let link = rels_a.links.entry(b_id).or_insert_with(RelationLink::new_friend);
        link.intensity = (link.intensity + amount).min(1.0);
        link.trust     = (link.trust     + amount * 0.5).min(1.0);
    }
    if let Ok(mut rels_b) = ecs.get::<&mut Relationships>(b) {
        let link = rels_b.links.entry(a_id).or_insert_with(RelationLink::new_friend);
        link.intensity = (link.intensity + amount).min(1.0);
        link.trust     = (link.trust     + amount * 0.5).min(1.0);
    }

    bus.emit(SimEvent::new(
        EventKind::RelationshipFormed,
        tick,
        serde_json::json!({ "a": a_id, "b": b_id }),
    ));
}

/// Record an attack in both parties' relationships.
pub fn record_attack(
    ecs: &mut World,
    attacker: hecs::Entity,
    victim: hecs::Entity,
) {
    let att_id = entity_to_u64(attacker);
    let _vic_id = entity_to_u64(victim);

    if let Ok(mut rels) = ecs.get::<&mut Relationships>(victim) {
        let link = rels.links.entry(att_id).or_insert_with(|| RelationLink {
            rel_type: RelationType::Enemy,
            intensity: 0.5,
            trust: 0.0,
            resentment: 0.6,
            respect: 0.1,
            attraction: 0.0,
        });
        link.resentment = (link.resentment + RESENTMENT_GROW).min(1.0);
        link.rel_type = RelationType::Enemy;
    }
}

/// Create family links between parent and child.
pub fn link_family(
    ecs: &mut World,
    parent: hecs::Entity,
    child: hecs::Entity,
) {
    let parent_id = entity_to_u64(parent);
    let child_id  = entity_to_u64(child);

    if let Ok(mut rels) = ecs.get::<&mut Relationships>(parent) {
        rels.links.insert(child_id, RelationLink::new_family());
    }
    if let Ok(mut rels) = ecs.get::<&mut Relationships>(child) {
        rels.links.insert(parent_id, RelationLink::new_family());
    }
}

pub fn entity_to_u64(e: hecs::Entity) -> u64 {
    e.id() as u64
}
