/// Ring buffer for memory usage history.
#[derive(Clone, Debug)]
pub struct MemoryHistory {
    pub used_percent: Vec<f64>,
    pub swap_percent: Vec<f64>,
    pub capacity: usize,
}

impl MemoryHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            used_percent: Vec::with_capacity(capacity),
            swap_percent: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn push(&mut self, used_pct: f64, swap_pct: f64) {
        if self.used_percent.len() >= self.capacity {
            self.used_percent.remove(0);
        }
        self.used_percent.push(used_pct);

        if self.swap_percent.len() >= self.capacity {
            self.swap_percent.remove(0);
        }
        self.swap_percent.push(swap_pct);
    }
}
