use std::collections::VecDeque;
use serde::{Deserialize, Serialize};

pub type EntityId = hecs::Entity;

/// All event types the simulation can emit.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EventKind {
    // Lifecycle
    AvatarBorn,
    AvatarDied,
    AvatarAged,
    // Needs
    HungerCritical,
    ThirstCritical,
    // Resources
    ResourceConsumed,
    ResourceDepleted,
    ResourceRegenerated,
    // Social
    RelationshipFormed,
    RelationshipBroken,
    ChildBorn,
    // Memory
    MemoryCreated,
    RumorSpread,
    // Groups
    GroupFormed,
    GroupDissolved,
    AvatarJoinedGroup,
    AvatarLeftGroup,
    LeaderElected,
    // Conflict
    ConflictStarted,
    ConflictResolved,
    AttackOccurred,
    AvatarKilled,
    // Economy
    TradeOccurred,
    ItemCrafted,
    // Culture
    BeliefSpread,
    RitualPerformed,
    MythCreated,
    // World
    SeasonChanged,
    ClimateEvent,
    // Tick
    TickCompleted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimEvent {
    pub kind: EventKind,
    pub tick: u64,
    pub data: serde_json::Value,
}

impl SimEvent {
    pub fn new(kind: EventKind, tick: u64, data: serde_json::Value) -> Self {
        Self { kind, tick, data }
    }
}

/// Decoupled pub/sub event bus.
/// Systems emit events into the queue; all handlers fire on flush().
pub struct EventBus {
    queue: VecDeque<SimEvent>,
    /// Recent events kept for the API to broadcast (capped at max_history).
    pub history: VecDeque<SimEvent>,
    max_history: usize,
}

impl EventBus {
    pub fn new(max_history: usize) -> Self {
        Self {
            queue: VecDeque::new(),
            history: VecDeque::new(),
            max_history,
        }
    }

    /// Enqueue an event for processing at end of tick.
    pub fn emit(&mut self, event: SimEvent) {
        self.queue.push_back(event);
    }

    /// Process all queued events. Returns the list of events processed.
    pub fn flush(&mut self) -> Vec<SimEvent> {
        let events: Vec<SimEvent> = self.queue.drain(..).collect();
        for event in &events {
            self.history.push_back(event.clone());
            if self.history.len() > self.max_history {
                self.history.pop_front();
            }
        }
        events
    }

    /// Drain recent history for API broadcast.
    pub fn drain_for_broadcast(&mut self) -> Vec<SimEvent> {
        self.history.drain(..).collect()
    }
}
