use std::collections::HashMap;

use crate::{ai::Strategy, sample::Sample};

pub struct MemoryStrategy {
    table: HashMap<(i32, i32), i32>,
}

impl MemoryStrategy {
    pub fn new() -> Self {
        Self { table: HashMap::new() }
    }
}

impl Strategy for MemoryStrategy {
    fn name(&self) -> &str {
        "memory"
    }

    fn predict(&self, a: i32, b: i32) -> (i32, f32) {
        // output
        self.table
            .iter()
            .find(|&(e, _)| e.0 == a && e.1 == b)
            .clone()
            .map(|(_, r)| (*r, 1.0))
            .unwrap()
    }

    fn learn(&mut self, sample: &Sample, reward: f32) {
        // learning and dopamining
    }
}
