//! Frame timing, fixed-timestep accumulator, and rolling FPS statistics.

use std::collections::VecDeque;

/// Maximum raw frame delta clamped to prevent simulation spiral-of-death.
const MAX_FRAME_DT: f32 = 0.1;

/// Number of frames retained in the rolling FPS/frame-time window.
const ROLLING_WINDOW_SIZE: usize = 60;

/// Tracks variable and fixed-timestep simulation timing across frames.
#[derive(Debug, Clone)]
pub struct GameTime {
    /// Scaled delta time for the current frame in seconds.
    pub dt: f32,
    /// Unscaled delta time for the current frame in seconds.
    pub unscaled_dt: f32,
    /// Total scaled elapsed simulation time in seconds.
    pub elapsed: f64,
    /// Total unscaled elapsed wall-clock time in seconds.
    pub unscaled_elapsed: f64,
    /// Fixed simulation step duration in seconds (default 1/60s).
    pub fixed_dt: f32,
    /// Accumulated scaled time waiting to be consumed by fixed updates.
    pub accumulator: f32,
    /// Global simulation speed multiplier (1.0 = real time, 0.0 = paused).
    pub time_scale: f32,
    /// Total rendered/processed frames since startup.
    pub frame_count: u64,
    /// Smoothed frames per second over the rolling window.
    pub fps: f32,
    /// Smoothed frame duration in milliseconds over the rolling window.
    pub frame_time_ms: f32,
    rolling_dts: VecDeque<f32>,
    rolling_sum: f32,
}

impl Default for GameTime {
    fn default() -> Self {
        Self::new()
    }
}

impl GameTime {
    /// Creates a new `GameTime` configured for a 60 Hz fixed timestep.
    pub fn new() -> Self {
        Self {
            dt: 0.0,
            unscaled_dt: 0.0,
            elapsed: 0.0,
            unscaled_elapsed: 0.0,
            fixed_dt: 1.0 / 60.0,
            accumulator: 0.0,
            time_scale: 1.0,
            frame_count: 0,
            fps: 0.0,
            frame_time_ms: 0.0,
            rolling_dts: VecDeque::with_capacity(ROLLING_WINDOW_SIZE),
            rolling_sum: 0.0,
        }
    }

    /// Advances frame timing by `raw_dt` seconds and updates rolling averages.
    pub fn advance(&mut self, raw_dt: f32) {
        let clamped_dt = if raw_dt.is_finite() {
            raw_dt.clamp(0.0, MAX_FRAME_DT)
        } else {
            0.0
        };

        self.unscaled_dt = clamped_dt;
        self.dt = clamped_dt * self.time_scale.max(0.0);
        self.unscaled_elapsed += f64::from(self.unscaled_dt);
        self.elapsed += f64::from(self.dt);
        self.accumulator += self.dt;
        self.frame_count += 1;

        if self.rolling_dts.len() == ROLLING_WINDOW_SIZE {
            if let Some(oldest) = self.rolling_dts.pop_front() {
                self.rolling_sum = (self.rolling_sum - oldest).max(0.0);
            }
        }
        self.rolling_dts.push_back(clamped_dt);
        self.rolling_sum += clamped_dt;

        let sample_count = self.rolling_dts.len() as f32;
        if sample_count > 0.0 && self.rolling_sum > 0.0 {
            let avg_dt = self.rolling_sum / sample_count;
            self.frame_time_ms = avg_dt * 1000.0;
            self.fps = 1.0 / avg_dt;
        } else {
            self.frame_time_ms = 0.0;
            self.fps = 0.0;
        }
    }

    /// Consumes one `fixed_dt` slice from the accumulator if available.
    pub fn consume_fixed_step(&mut self) -> bool {
        if self.accumulator >= self.fixed_dt && self.fixed_dt > 0.0 {
            self.accumulator -= self.fixed_dt;
            true
        } else {
            false
        }
    }

    /// Normalized `[0.0, 1.0)` remainder for rendering interpolation between fixed ticks.
    pub fn interpolation_alpha(&self) -> f32 {
        if self.fixed_dt > 0.0 {
            (self.accumulator / self.fixed_dt).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_step_accumulates_and_consumes() {
        let mut time = GameTime::new();
        time.advance(1.0 / 30.0);
        assert_eq!(time.frame_count, 1);

        let mut steps = 0;
        while time.consume_fixed_step() {
            steps += 1;
        }
        assert_eq!(steps, 2);
        assert!(time.accumulator < time.fixed_dt);
    }

    #[test]
    fn rolling_window_computes_fps() {
        let mut time = GameTime::new();
        for _ in 0..80 {
            time.advance(1.0 / 60.0);
        }
        assert!((time.fps - 60.0).abs() < 0.5, "fps was {}", time.fps);
        assert!(
            (time.frame_time_ms - (1000.0 / 60.0)).abs() < 0.2,
            "frame_time_ms was {}",
            time.frame_time_ms
        );
    }

    #[test]
    fn clamps_large_dt_and_respects_time_scale() {
        let mut time = GameTime::new();
        time.time_scale = 0.5;
        time.advance(5.0);
        assert!((time.unscaled_dt - MAX_FRAME_DT).abs() < 1e-6);
        assert!((time.dt - MAX_FRAME_DT * 0.5).abs() < 1e-6);
    }
}
