/// Ring buffer for CPU usage history.
#[derive(Clone, Debug)]
pub struct CpuHistory {
    /// History for total CPU
    pub total: Vec<f64>,
    /// History per core
    pub per_core: Vec<Vec<f64>>,
    pub capacity: usize,
}

impl CpuHistory {
    pub fn new(capacity: usize, num_cores: usize) -> Self {
        Self {
            total: Vec::with_capacity(capacity),
            per_core: vec![Vec::with_capacity(capacity); num_cores],
            capacity,
        }
    }

    pub fn push(&mut self, total: f64, per_core: &[f64]) {
        if self.total.len() >= self.capacity {
            self.total.remove(0);
        }
        self.total.push(total);

        for (i, &val) in per_core.iter().enumerate() {
            if i >= self.per_core.len() {
                self.per_core.push(Vec::with_capacity(self.capacity));
            }
            if self.per_core[i].len() >= self.capacity {
                self.per_core[i].remove(0);
            }
            self.per_core[i].push(val);
        }
    }

    pub fn latest_total(&self) -> f64 {
        self.total.last().copied().unwrap_or(0.0)
    }
}
