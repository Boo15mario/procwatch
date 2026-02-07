/// Ring buffer for network rate history.
#[derive(Clone, Debug)]
pub struct NetworkHistory {
    pub rx_rates: Vec<f64>,
    pub tx_rates: Vec<f64>,
    pub capacity: usize,
    pub peak_rate: f64,
}

impl NetworkHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            rx_rates: Vec::with_capacity(capacity),
            tx_rates: Vec::with_capacity(capacity),
            capacity,
            peak_rate: 1024.0, // Minimum 1 KiB/s scale
        }
    }

    pub fn push(&mut self, rx: f64, tx: f64) {
        if self.rx_rates.len() >= self.capacity {
            self.rx_rates.remove(0);
        }
        self.rx_rates.push(rx);

        if self.tx_rates.len() >= self.capacity {
            self.tx_rates.remove(0);
        }
        self.tx_rates.push(tx);

        // Update peak for auto-scaling
        let max_val = rx.max(tx);
        if max_val > self.peak_rate {
            self.peak_rate = max_val;
        }
        // Gradually decay peak
        self.peak_rate *= 0.999;
        if self.peak_rate < 1024.0 {
            self.peak_rate = 1024.0;
        }
    }
}
