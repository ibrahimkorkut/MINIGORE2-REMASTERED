//! Queued audio event commands for decoupled gameplay/VFX triggers.

use glam::Vec3;

/// High-level audio command emitted by gameplay systems.
#[derive(Debug, Clone)]
pub enum AudioEvent {
    PlaySfx {
        id: String,
        volume: f32,
    },
    PlaySfx3D {
        id: String,
        emitter_pos: Vec3,
        listener_pos: Vec3,
        max_distance: f32,
    },
    PlayMusic {
        id: String,
        volume: f32,
    },
    StopMusic,
    PlayVoice {
        id: String,
        volume: f32,
    },
    StopVoice,
    SetMusicDuck {
        ducked: bool,
    },
    SetVolumes {
        master: f32,
        sfx: f32,
        music: f32,
    },
}
