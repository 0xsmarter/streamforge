use std::time::{Duration, Instant};

// Simple frame-based animation state.
// Tracks progress to allow for smooth transitions or pulse effects.
pub struct AnimationState {
    last_tick: Instant,
    frame_count: usize,
}

impl Default for AnimationState {
    fn default() -> Self {
        Self {
            last_tick: Instant::now(),
            frame_count: 0,
        }
    }
}

impl AnimationState {
    /// Advances the animation state if enough time has passed.
    /// Returns true if a frame trick occured .
    pub fn tick(&mut self, tick_rate: Duration) -> bool {
        let now = Instant::now();
        if now - self.last_tick >= tick_rate {
            self.last_tick = now;
            self.frame_count = self.frame_count.wrapping_add(1);
            return true;
        }
        false
    }

    pub fn frame(&self) -> usize {
        self.frame_count
    }

    // Generates a sine wave value (0.0 to 1.0) based on current frame and period.
    pub fn sine_wave(&self, period: usize) -> f64 {
        let x = self.frame_count % period;
        let phase = (x as f64 / period as f64) * 2.0 * std::f64::consts::PI;
        (1.0 + phase.sin()) / 2.0
    }
}
