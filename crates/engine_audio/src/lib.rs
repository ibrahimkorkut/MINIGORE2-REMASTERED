//! Kira 0.9 audio manager, sound cache, 3D distance attenuation/panning, and headless fallback.

pub mod audio_events;
pub mod audio_manager;
pub mod audio_sources;

pub use audio_events::AudioEvent;
pub use audio_manager::{compute_spatial_attenuation, AudioManager};
pub use audio_sources::SoundCache;
