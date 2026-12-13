//! Decoded sound asset cache backed by Kira `StaticSoundData`.

use kira::sound::static_sound::StaticSoundData;
use std::collections::HashMap;
use std::path::Path;

/// In-memory cache of decoded sound effects and music tracks keyed by string ID.
#[derive(Default)]
pub struct SoundCache {
    sounds: HashMap<String, StaticSoundData>,
}

impl SoundCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads an audio file (`.wav`, `.ogg`, `.mp3`, `.flac`) from disk and caches it under `id`.
    pub fn load(&mut self, id: impl Into<String>, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let data = StaticSoundData::from_file(path.as_ref())?;
        self.sounds.insert(id.into(), data);
        Ok(())
    }

    /// Inserts pre-built `StaticSoundData` directly.
    pub fn insert(&mut self, id: impl Into<String>, data: StaticSoundData) {
        self.sounds.insert(id.into(), data);
    }

    pub fn get(&self, id: &str) -> Option<&StaticSoundData> {
        self.sounds.get(id)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.sounds.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.sounds.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sounds.is_empty()
    }
}
