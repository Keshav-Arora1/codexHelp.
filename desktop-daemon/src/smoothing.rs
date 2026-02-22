//! Adaptive low-pass smoothing for relative pointer deltas.

#[derive(Debug, Clone)]
pub struct AdaptiveSmoother {
    alpha_slow: f32,
    alpha_fast: f32,
    threshold: f32,
    x: f32,
    y: f32,
}

impl Default for AdaptiveSmoother {
    fn default() -> Self {
        Self::new()
    }
}

impl AdaptiveSmoother {
    pub fn new() -> Self {
        Self {
            alpha_slow: 0.25,
            alpha_fast: 0.75,
            threshold: 4.0,
            x: 0.0,
            y: 0.0,
        }
    }

    pub fn apply(&mut self, dx: i32, dy: i32) -> (i32, i32) {
        let mag = ((dx * dx + dy * dy) as f32).sqrt();
        let a = if mag > self.threshold {
            self.alpha_fast
        } else {
            self.alpha_slow
        };
        self.x = (1.0 - a) * self.x + a * dx as f32;
        self.y = (1.0 - a) * self.y + a * dy as f32;
        (self.x.round() as i32, self.y.round() as i32)
    }
}
