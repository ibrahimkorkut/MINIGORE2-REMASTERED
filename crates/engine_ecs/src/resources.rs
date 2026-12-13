//! Shared ECS resources bridging engine runtime state and debugging metrics.

use bevy_ecs::prelude::Resource;
use engine_core::{GameTime, InputState};
use serde::{Deserialize, Serialize};
use std::ops::{Deref, DerefMut};

/// ECS resource wrapping `GameTime`.
#[derive(Resource, Debug, Clone, Default)]
pub struct TimeResource(pub GameTime);

impl Deref for TimeResource {
    type Target = GameTime;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for TimeResource {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// ECS resource wrapping `InputState`.
#[derive(Resource, Debug, Default)]
pub struct InputResource(pub InputState);

impl Deref for InputResource {
    type Target = InputState;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for InputResource {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// Live performance and profiling telemetry consumed by the F3 debug overlay.
#[derive(Resource, Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DebugMetrics {
    pub fps: f32,
    pub frame_time_ms: f32,
    pub entity_count: usize,
    pub enemy_count: usize,
    pub draw_calls: u32,
    pub triangle_count: u32,
    pub memory_mb: f32,
    pub gpu_name: String,
    pub gpu_backend: String,
}

impl Default for DebugMetrics {
    fn default() -> Self {
        Self {
            fps: 0.0,
            frame_time_ms: 0.0,
            entity_count: 0,
            enemy_count: 0,
            draw_calls: 0,
            triangle_count: 0,
            memory_mb: 0.0,
            gpu_name: String::from("Unknown"),
            gpu_backend: String::from("Unknown"),
        }
    }
}
