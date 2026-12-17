//! Kira 0.9 `AudioManager` with 3D spatial attenuation, stereo panning, and safe headless fallback.

use crate::audio_events::AudioEvent;
use crate::audio_sources::SoundCache;
use glam::Vec3;
use kira::manager::backend::DefaultBackend;
use kira::manager::{AudioManager as KiraManager, AudioManagerSettings};
use kira::sound::static_sound::StaticSoundHandle;
use kira::sound::PlaybackState;
use kira::tween::Tween;
use kira::Volume;
use std::collections::VecDeque;
use std::path::Path;
use std::time::Duration;

/// Computes `(gain [0..1], stereo_panning [-1..1])` for a 3D sound emitter.
/// Kira panning uses `0.0` = hard left, `0.5` = center, `1.0` = hard right.
pub fn compute_spatial_attenuation(
    emitter_pos: Vec3,
    listener_pos: Vec3,
    max_distance: f32,
) -> (f32, f32) {
    let max_dist = max_distance.max(0.01);
    let delta = emitter_pos - listener_pos;
    let dist = delta.length();
    if dist >= max_dist {
        return (0.0, 0.5);
    }

    let linear = 1.0 - (dist / max_dist);
    let gain = (linear * linear).clamp(0.0, 1.0);
    let pan_offset = (delta.x / max_dist).clamp(-1.0, 1.0);
    let panning = (0.5 + pan_offset * 0.5).clamp(0.0, 1.0);
    (gain, panning)
}

const MAX_QUEUED_VOICES: usize = 4;

/// Manages SFX, looping music, non-overlapping dialogue voice playback, BGM ducking, and fallback.
pub struct AudioManager {
    backend: Option<KiraManager<DefaultBackend>>,
    cache: SoundCache,
    music_handle: Option<StaticSoundHandle>,
    music_base_volume: f32,
    music_duck_factor: f32,
    voice_handle: Option<StaticSoundHandle>,
    voice_base_volume: f32,
    voice_queue: VecDeque<(String, f32)>,
    active_voice_id: Option<String>,
    #[cfg(test)]
    test_simulated_voice_playing: bool,
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
}

impl Default for AudioManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioManager {
    /// Initializes the audio device via Kira. Never panics: if audio hardware
    /// is unavailable (e.g. headless CI), switches cleanly to disabled no-op mode.
    pub fn new() -> Self {
        let backend = match KiraManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(manager) => Some(manager),
            Err(err) => {
                tracing::warn!("Audio device unavailable, running in disabled no-op mode: {err}");
                None
            }
        };

        Self {
            backend,
            cache: SoundCache::new(),
            music_handle: None,
            music_base_volume: 1.0,
            music_duck_factor: 1.0,
            voice_handle: None,
            voice_base_volume: 1.0,
            voice_queue: VecDeque::with_capacity(MAX_QUEUED_VOICES),
            active_voice_id: None,
            #[cfg(test)]
            test_simulated_voice_playing: false,
            master_volume: 0.8,
            sfx_volume: 1.0,
            music_volume: 0.6,
        }
    }

    /// Creates an explicitly disabled audio manager for deterministic headless tests.
    pub fn new_headless() -> Self {
        Self {
            backend: None,
            cache: SoundCache::new(),
            music_handle: None,
            music_base_volume: 1.0,
            music_duck_factor: 1.0,
            voice_handle: None,
            voice_base_volume: 1.0,
            voice_queue: VecDeque::with_capacity(MAX_QUEUED_VOICES),
            active_voice_id: None,
            #[cfg(test)]
            test_simulated_voice_playing: false,
            master_volume: 0.8,
            sfx_volume: 1.0,
            music_volume: 0.6,
        }
    }

    /// Returns `true` if a real audio backend is active.
    pub fn is_enabled(&self) -> bool {
        self.backend.is_some()
    }

    /// Loads a sound file from disk and stores it in the cache under `id`.
    pub fn load_sound(&mut self, id: &str, path: impl AsRef<Path>) -> anyhow::Result<()> {
        self.cache.load(id, path)
    }

    pub fn has_sound(&self, id: &str) -> bool {
        self.cache.contains(id)
    }

    /// Plays a 2D non-positional sound effect scaled by `master_volume * sfx_volume * volume`.
    pub fn play_sfx(&mut self, id: &str, volume: f32) {
        let Some(manager) = self.backend.as_mut() else {
            return;
        };
        let Some(data) = self.cache.get(id) else {
            tracing::debug!("play_sfx: sound '{id}' not loaded");
            return;
        };
        let gain = (volume.clamp(0.0, 2.0) * self.sfx_volume * self.master_volume).max(0.0);
        let sound = data.clone().volume(Volume::Amplitude(f64::from(gain)));
        if let Err(err) = manager.play(sound) {
            tracing::warn!("Failed to play SFX '{id}': {err}");
        }
    }

    /// Plays a 3D positional sound effect with distance attenuation and stereo panning.
    pub fn play_sfx_3d(
        &mut self,
        id: &str,
        emitter_pos: Vec3,
        listener_pos: Vec3,
        max_distance: f32,
    ) {
        let (atten, panning) = compute_spatial_attenuation(emitter_pos, listener_pos, max_distance);
        if atten <= 0.001 {
            return;
        }
        let Some(manager) = self.backend.as_mut() else {
            return;
        };
        let Some(data) = self.cache.get(id) else {
            tracing::debug!("play_sfx_3d: sound '{id}' not loaded");
            return;
        };
        let gain = (atten * self.sfx_volume * self.master_volume).max(0.0);
        let sound = data
            .clone()
            .volume(Volume::Amplitude(f64::from(gain)))
            .panning(f64::from(panning));
        if let Err(err) = manager.play(sound) {
            tracing::warn!("Failed to play 3D SFX '{id}': {err}");
        }
    }

    /// Plays a looping music track, stopping any previously active track.
    pub fn play_music(&mut self, id: &str, volume: f32) {
        self.stop_music();
        self.music_base_volume = volume.clamp(0.0, 2.0);
        let Some(manager) = self.backend.as_mut() else {
            return;
        };
        let Some(data) = self.cache.get(id) else {
            tracing::debug!("play_music: track '{id}' not loaded");
            return;
        };
        let gain = (self.music_base_volume
            * self.music_volume
            * self.master_volume
            * self.music_duck_factor)
            .max(0.0);
        let sound = data
            .clone()
            .loop_region(..)
            .volume(Volume::Amplitude(f64::from(gain)));
        match manager.play(sound) {
            Ok(handle) => self.music_handle = Some(handle),
            Err(err) => tracing::warn!("Failed to play music '{id}': {err}"),
        }
    }

    /// Stops the currently playing music track with a short fade-out.
    pub fn stop_music(&mut self) {
        if let Some(mut handle) = self.music_handle.take() {
            handle.stop(Tween {
                duration: Duration::from_millis(120),
                ..Default::default()
            });
        }
    }

    /// Returns `true` if a voice line is currently playing or fading out on the exclusive voice channel.
    pub fn is_voice_playing(&self) -> bool {
        #[cfg(test)]
        if self.test_simulated_voice_playing {
            return true;
        }
        self.voice_handle.as_ref().is_some_and(|h| {
            matches!(h.state(), PlaybackState::Playing | PlaybackState::Stopping)
        })
    }

    /// Number of voice clips waiting in the sequential voice queue.
    pub fn pending_voice_count(&self) -> usize {
        self.voice_queue.len()
    }

    fn start_voice_now(&mut self, id: &str, volume: f32) {
        if let Some(mut prev) = self.voice_handle.take() {
            prev.stop(Tween {
                duration: Duration::from_millis(30),
                ..Default::default()
            });
        }
        self.voice_base_volume = volume.clamp(0.0, 2.0);
        self.active_voice_id = Some(id.to_string());
        let Some(manager) = self.backend.as_mut() else {
            return;
        };
        let Some(data) = self.cache.get(id) else {
            tracing::debug!("play_voice: sound '{id}' not loaded");
            self.active_voice_id = None;
            return;
        };
        let gain = (self.voice_base_volume * self.sfx_volume * self.master_volume).max(0.0);
        let sound = data.clone().volume(Volume::Amplitude(f64::from(gain)));
        match manager.play(sound) {
            Ok(handle) => self.voice_handle = Some(handle),
            Err(err) => {
                self.active_voice_id = None;
                tracing::warn!("Failed to play voice '{id}': {err}");
            }
        }
    }

    /// Plays an exclusive cutscene voice line immediately, clearing any queued gameplay voices.
    pub fn play_voice(&mut self, id: &str, volume: f32) {
        self.voice_queue.clear();
        self.start_voice_now(id, volume);
    }

    /// Plays a voice clip immediately if the voice channel is free, or queues it sequentially
    /// (up to 4 entries, deduplicating consecutive repeats) so hero and boss voices never overlap.
    pub fn enqueue_voice(&mut self, id: &str, volume: f32) {
        if !self.is_voice_playing() && self.voice_queue.is_empty() {
            self.start_voice_now(id, volume);
            return;
        }
        if self.voice_queue.len() >= MAX_QUEUED_VOICES {
            return;
        }
        let last_or_active = self
            .voice_queue
            .back()
            .map(|(q_id, _)| q_id.as_str())
            .or(self.active_voice_id.as_deref());
        if last_or_active == Some(id) {
            return;
        }
        self.voice_queue.push_back((id.to_string(), volume));
    }

    /// Advances the sequential voice channel: releases finished handles and starts the next queued voice.
    pub fn update(&mut self) {
        if let Some(handle) = self.voice_handle.as_ref() {
            if matches!(handle.state(), PlaybackState::Stopped) {
                self.voice_handle = None;
                self.active_voice_id = None;
            }
        }
        if !self.is_voice_playing() {
            if let Some((next_id, next_vol)) = self.voice_queue.pop_front() {
                self.start_voice_now(&next_id, next_vol);
            }
        }
    }

    /// Stops any active cutscene/queued dialogue voice cleanly.
    pub fn stop_voice(&mut self) {
        self.voice_queue.clear();
        self.active_voice_id = None;
        #[cfg(test)]
        {
            self.test_simulated_voice_playing = false;
        }
        if let Some(mut handle) = self.voice_handle.take() {
            handle.stop(Tween {
                duration: Duration::from_millis(45),
                ..Default::default()
            });
        }
    }

    /// Ducks or restores looping music volume while Story Mode dialogue is playing.
    pub fn set_music_duck(&mut self, ducked: bool) {
        let factor = if ducked { 0.28 } else { 1.0 };
        if (self.music_duck_factor - factor).abs() < 1e-4 {
            return;
        }
        self.music_duck_factor = factor;
        if let Some(handle) = self.music_handle.as_mut() {
            let gain = (self.music_base_volume
                * self.music_volume
                * self.master_volume
                * self.music_duck_factor)
                .max(0.0);
            handle.set_volume(
                Volume::Amplitude(f64::from(gain)),
                Tween {
                    duration: Duration::from_millis(180),
                    ..Default::default()
                },
            );
        }
    }

    /// Updates master, SFX, and music channel volumes `[0.0, 1.0]`.
    pub fn set_volumes(&mut self, master: f32, sfx: f32, music: f32) {
        self.master_volume = master.clamp(0.0, 1.0);
        self.sfx_volume = sfx.clamp(0.0, 1.0);
        self.music_volume = music.clamp(0.0, 1.0);

        if let Some(handle) = self.music_handle.as_mut() {
            let gain = (self.music_base_volume
                * self.music_volume
                * self.master_volume
                * self.music_duck_factor)
                .max(0.0);
            handle.set_volume(
                Volume::Amplitude(f64::from(gain)),
                Tween {
                    duration: Duration::from_millis(50),
                    ..Default::default()
                },
            );
        }
        if let Some(handle) = self.voice_handle.as_mut() {
            let gain = (self.voice_base_volume * self.sfx_volume * self.master_volume).max(0.0);
            handle.set_volume(
                Volume::Amplitude(f64::from(gain)),
                Tween {
                    duration: Duration::from_millis(50),
                    ..Default::default()
                },
            );
        }
    }

    /// Dispatches a queued `AudioEvent`.
    pub fn handle_event(&mut self, event: &AudioEvent) {
        match event {
            AudioEvent::PlaySfx { id, volume } => self.play_sfx(id, *volume),
            AudioEvent::PlaySfx3D {
                id,
                emitter_pos,
                listener_pos,
                max_distance,
            } => self.play_sfx_3d(id, *emitter_pos, *listener_pos, *max_distance),
            AudioEvent::PlayMusic { id, volume } => self.play_music(id, *volume),
            AudioEvent::StopMusic => self.stop_music(),
            AudioEvent::PlayVoice { id, volume } => self.play_voice(id, *volume),
            AudioEvent::StopVoice => self.stop_voice(),
            AudioEvent::SetMusicDuck { ducked } => self.set_music_duck(*ducked),
            AudioEvent::SetVolumes { master, sfx, music } => {
                self.set_volumes(*master, *sfx, *music)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_audio_manager_handles_calls_without_panic() {
        let mut audio = AudioManager::new_headless();
        assert!(!audio.is_enabled());
        audio.set_volumes(0.5, 0.8, 0.4);
        audio.play_sfx("missing_sfx", 1.0);
        audio.play_sfx_3d("missing_sfx", Vec3::new(3.0, 0.0, 0.0), Vec3::ZERO, 20.0);
        audio.play_music("missing_bgm", 0.7);
        audio.set_music_duck(true);
        audio.play_voice("missing_dlg", 1.0);
        audio.stop_voice();
        audio.set_music_duck(false);
        audio.stop_music();
    }

    #[test]
    fn spatial_attenuation_and_panning_behave_accurately() {
        let (gain_center, pan_center) =
            compute_spatial_attenuation(Vec3::ZERO, Vec3::ZERO, 20.0);
        assert!((gain_center - 1.0).abs() < 1e-5);
        assert!((pan_center - 0.5).abs() < 1e-5);

        let (gain_right, pan_right) =
            compute_spatial_attenuation(Vec3::new(10.0, 0.0, 0.0), Vec3::ZERO, 20.0);
        assert!((gain_right - 0.25).abs() < 1e-5);
        assert!(pan_right > 0.7);

        let (gain_far, _) =
            compute_spatial_attenuation(Vec3::new(25.0, 0.0, 0.0), Vec3::ZERO, 20.0);
        assert_eq!(gain_far, 0.0);
    }

    #[test]
    fn real_audio_manager_init_never_panics() {
        let mut audio = AudioManager::new();
        audio.set_volumes(0.9, 0.8, 0.7);
        assert!((audio.master_volume - 0.9).abs() < 1e-5);
    }

    #[test]
    fn enqueue_voice_queues_and_stop_voice_clears_queue() {
        let mut audio = AudioManager::new_headless();
        audio.test_simulated_voice_playing = true;
        audio.active_voice_id = Some("sfx_metusalem_voice".to_string());

        audio.enqueue_voice("vox_john_boss_1", 0.95);
        audio.enqueue_voice("vox_john_boss_1", 0.95); // consecutive duplicate skipped
        audio.enqueue_voice("vox_john_beast_1", 0.95);
        assert_eq!(audio.pending_voice_count(), 2);

        audio.test_simulated_voice_playing = false;
        audio.update();
        assert_eq!(audio.pending_voice_count(), 1);
        assert_eq!(audio.active_voice_id.as_deref(), Some("vox_john_boss_1"));

        audio.stop_voice();
        assert_eq!(audio.pending_voice_count(), 0);
        assert!(audio.active_voice_id.is_none());
    }

    #[test]
    fn play_voice_clears_queued_voices() {
        let mut audio = AudioManager::new_headless();
        audio.test_simulated_voice_playing = true;
        audio.enqueue_voice("vox_john_boss_1", 0.95);
        audio.enqueue_voice("vox_john_kill_1", 0.95);
        assert_eq!(audio.pending_voice_count(), 2);

        audio.play_voice("dlg_ch01_boss_01", 1.05);
        assert_eq!(audio.pending_voice_count(), 0);
        assert_eq!(audio.active_voice_id.as_deref(), Some("dlg_ch01_boss_01"));
    }
}
