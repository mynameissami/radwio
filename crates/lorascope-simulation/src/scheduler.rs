use std::cmp::Ordering;
use std::collections::BinaryHeap;

use lorascope_domain::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub enum ScheduledAction {
    NodePeriodicTransmission {
        node_id: NodeId,
    },
    CompleteTransmission {
        packet_id: PacketId,
    },
    AckTimeout {
        packet_id: PacketId,
        attempt: u8,
    },
    Retransmit {
        source_id: NodeId,
        seq: u32,
        payload: String,
        attempt: u8,
    },
    ForwardHop {
        packet_id: PacketId,
        relay_id: NodeId,
        next_hop: NodeId,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScheduledItem {
    pub execute_at_ms: u64,
    pub order: u64,
    pub action: ScheduledAction,
}

impl Eq for ScheduledItem {}

impl Ord for ScheduledItem {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .execute_at_ms
            .cmp(&self.execute_at_ms)
            .then_with(|| other.order.cmp(&self.order))
    }
}

impl PartialOrd for ScheduledItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Default)]
pub struct EventScheduler {
    queue: BinaryHeap<ScheduledItem>,
    counter: u64,
}

impl EventScheduler {
    pub fn new() -> Self {
        Self {
            queue: BinaryHeap::new(),
            counter: 0,
        }
    }

    pub fn schedule(&mut self, execute_at_ms: u64, action: ScheduledAction) {
        self.counter += 1;
        self.queue.push(ScheduledItem {
            execute_at_ms,
            order: self.counter,
            action,
        });
    }

    pub fn peek_time(&self) -> Option<u64> {
        self.queue.peek().map(|item| item.execute_at_ms)
    }

    pub fn pop(&mut self) -> Option<ScheduledItem> {
        self.queue.pop()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.counter = 0;
    }
}
