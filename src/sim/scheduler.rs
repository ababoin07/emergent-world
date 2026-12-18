// Multirate scheduler for Emergent Worlds
// Manages independent update cadences for different subsystems
// on a single authoritative clock.

use std::collections::BinaryHeap;
use std::cmp::Ordering;

/// A scheduled event with a due tick and priority.
/// Events are processed in order of (due_tick, priority, sequence_number).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledEvent {
    pub due_tick: u64,
    pub priority: u8,
    pub sequence: u64,
    pub event_id: u64,
}

impl ScheduledEvent {
    pub fn new(due_tick: u64, priority: u8, sequence: u64, event_id: u64) -> Self {
        ScheduledEvent {
            due_tick,
            priority,
            sequence,
            event_id,
        }
    }
}

// Reverse ordering for BinaryHeap (min-heap behavior):
// Earlier due_tick comes out first, then lower priority value (higher priority)
impl PartialOrd for ScheduledEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ScheduledEvent {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is a max-heap, so we reverse the comparison
        // to get min-heap behavior: smallest due_tick first
        other
            .due_tick
            .cmp(&self.due_tick)
            .then_with(|| other.priority.cmp(&self.priority))
            .then_with(|| self.sequence.cmp(&other.sequence))
    }
}

/// Event types that the scheduler can handle.
/// Each subsystem registers its own event handlers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventType {
    Movement,
    NeedsUpdate,
    Decision,
    VegetationGrowth,
    LifeEvent,
    AnimalBehavior,
    Custom(u16),
}

/// A registration for a recurring or one-shot event.
#[derive(Debug, Clone)]
pub struct EventRegistration {
    pub event_id: u64,
    pub event_type: EventType,
    pub entity_id: Option<u64>,
    pub due_tick: u64,
    pub interval_ticks: Option<u64>,
    pub priority: u8,
}

impl EventRegistration {
    pub fn one_shot(event_id: u64, event_type: EventType, due_tick: u64, priority: u8) -> Self {
        EventRegistration {
            event_id,
            event_type,
            entity_id: None,
            due_tick,
            interval_ticks: None,
            priority,
        }
    }

    pub fn recurring(
        event_id: u64,
        event_type: EventType,
        entity_id: Option<u64>,
        start_tick: u64,
        interval_ticks: u64,
        priority: u8,
    ) -> Self {
        EventRegistration {
            event_id,
            event_type,
            entity_id,
            due_tick: start_tick,
            interval_ticks: Some(interval_ticks),
            priority,
        }
    }
}

/// The multirate scheduler.
/// Maintains an event queue and processes events in due-tick order.
pub struct Scheduler {
    event_queue: BinaryHeap<ScheduledEvent>,
    next_sequence: u64,
    next_event_id: u64,
    /// Map from event_id to registration for recurring events
    registrations: std::collections::HashMap<u64, EventRegistration>,
    /// Set of cancelled event IDs to skip during collection
    cancelled: std::collections::HashSet<u64>,
}

impl Scheduler {
    pub fn new() -> Self {
        Scheduler {
            event_queue: BinaryHeap::new(),
            next_sequence: 0,
            next_event_id: 1,
            registrations: std::collections::HashMap::new(),
            cancelled: std::collections::HashSet::new(),
        }
    }

    /// Schedule a one-shot event.
    pub fn schedule_once(&mut self, event_type: EventType, due_tick: u64, priority: u8) -> u64 {
        let event_id = self.next_event_id;
        self.next_event_id += 1;
        let sequence = self.next_sequence;
        self.next_sequence += 1;

        let event = ScheduledEvent::new(due_tick, priority, sequence, event_id);
        self.event_queue.push(event);

        let reg = EventRegistration::one_shot(event_id, event_type, due_tick, priority);
        self.registrations.insert(event_id, reg);

        event_id
    }

    /// Schedule a recurring event.
    pub fn schedule_recurring(
        &mut self,
        event_type: EventType,
        entity_id: Option<u64>,
        start_tick: u64,
        interval_ticks: u64,
        priority: u8,
    ) -> u64 {
        let event_id = self.next_event_id;
        self.next_event_id += 1;
        let sequence = self.next_sequence;
        self.next_sequence += 1;

        let event = ScheduledEvent::new(start_tick, priority, sequence, event_id);
        self.event_queue.push(event);

        let reg = EventRegistration::recurring(
            event_id,
            event_type,
            entity_id,
            start_tick,
            interval_ticks,
            priority,
        );
        self.registrations.insert(event_id, reg);

        event_id
    }

    /// Cancel a scheduled event.
    pub fn cancel(&mut self, event_id: u64) -> bool {
        if self.registrations.remove(&event_id).is_some() {
            self.cancelled.insert(event_id);
            true
        } else {
            false
        }
    }

    /// Get the next due event without removing it.
    pub fn peek_next(&self) -> Option<&ScheduledEvent> {
        self.event_queue.peek()
    }

    /// Get the number of pending events (excluding cancelled).
    pub fn pending_count(&self) -> usize {
        self.event_queue.len().saturating_sub(self.cancelled.len())
    }

    /// Process all events due at or before the given tick.
    /// Returns the events that were processed.
    /// The caller is responsible for actually executing the event logic.
    pub fn collect_due_events(&mut self, current_tick: u64) -> Vec<(u64, EventType, Option<u64>)> {
        let mut due_events = Vec::new();

        while let Some(event) = self.event_queue.peek() {
            if event.due_tick > current_tick {
                break;
            }

            let event = self.event_queue.pop().unwrap();
            let event_id = event.event_id;

            // Skip cancelled events
            if self.cancelled.contains(&event_id) {
                self.cancelled.remove(&event_id);
                continue;
            }

            if let Some(reg) = self.registrations.get(&event_id) {
                due_events.push((event_id, reg.event_type, reg.entity_id));

                // Reschedule recurring events
                if let Some(interval) = reg.interval_ticks {
                    let next_due = event.due_tick + interval;
                    let sequence = self.next_sequence;
                    self.next_sequence += 1;

                    let next_event = ScheduledEvent::new(next_due, reg.priority, sequence, event_id);
                    self.event_queue.push(next_event);

                    // Update registration
                    let mut updated_reg = reg.clone();
                    updated_reg.due_tick = next_due;
                    self.registrations.insert(event_id, updated_reg);
                } else {
                    // One-shot event, remove registration
                    self.registrations.remove(&event_id);
                }
            }
        }

        due_events
    }

    /// Get all pending events (for save/load).
    pub fn pending_events(&self) -> Vec<ScheduledEvent> {
        self.event_queue.iter().cloned().collect()
    }

    /// Restore scheduler state from saved events.
    pub fn restore(&mut self, events: Vec<ScheduledEvent>) {
        self.event_queue = events.into_iter().collect();
        // Rebuild registrations from events
        // Note: This is simplified; a full implementation would need
        // to serialize registration metadata too.
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scheduler_one_shot() {
        let mut scheduler = Scheduler::new();
        let event_id = scheduler.schedule_once(EventType::Movement, 10, 5);

        assert_eq!(scheduler.pending_count(), 1);

        // Not due yet
        let due = scheduler.collect_due_events(5);
        assert_eq!(due.len(), 0);
        assert_eq!(scheduler.pending_count(), 1);

        // Due now
        let due = scheduler.collect_due_events(10);
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].0, event_id);
        assert_eq!(due[0].1, EventType::Movement);
        assert_eq!(scheduler.pending_count(), 0);
    }

    #[test]
    fn test_scheduler_recurring() {
        let mut scheduler = Scheduler::new();
        let _event_id = scheduler.schedule_recurring(EventType::NeedsUpdate, Some(42), 0, 5, 3);

        // Process at tick 0
        let due = scheduler.collect_due_events(0);
        assert_eq!(due.len(), 1);
        assert_eq!(scheduler.pending_count(), 1); // Rescheduled

        // Process at tick 5
        let due = scheduler.collect_due_events(5);
        assert_eq!(due.len(), 1);
        assert_eq!(scheduler.pending_count(), 1); // Rescheduled

        // Process at tick 10
        let due = scheduler.collect_due_events(10);
        assert_eq!(due.len(), 1);
        assert_eq!(scheduler.pending_count(), 1); // Rescheduled
    }

    #[test]
    fn test_scheduler_priority_order() {
        let mut scheduler = Scheduler::new();
        scheduler.schedule_once(EventType::Movement, 10, 5);
        scheduler.schedule_once(EventType::NeedsUpdate, 10, 1); // Higher priority
        scheduler.schedule_once(EventType::Decision, 10, 9);

        let due = scheduler.collect_due_events(10);
        assert_eq!(due.len(), 3);
        // Should be ordered by priority: 1, 5, 9
        assert_eq!(due[0].1, EventType::NeedsUpdate);
        assert_eq!(due[1].1, EventType::Movement);
        assert_eq!(due[2].1, EventType::Decision);
    }

    #[test]
    fn test_scheduler_cancel() {
        let mut scheduler = Scheduler::new();
        let event_id = scheduler.schedule_once(EventType::Movement, 10, 5);

        assert!(scheduler.cancel(event_id));
        assert_eq!(scheduler.pending_count(), 0);

        let due = scheduler.collect_due_events(10);
        assert_eq!(due.len(), 0);
    }
}
