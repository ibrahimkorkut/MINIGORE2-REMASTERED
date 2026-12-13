//! Texture loading via `image` plus procedural RGBA8 fallback textures.

use crate::AssetError;
use std::path::Path;

/// CPU-side RGBA8 texture data ready for GPU upload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedTexture {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

impl LoadedTexture {
    /// Creates a texture from raw RGBA8 pixel bytes, validating buffer length.
    pub fn from_rgba8(width: u32, height: u32, rgba8: Vec<u8>) -> Result<Self, AssetError> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| AssetError::InvalidData("Texture dimensions overflow".to_string()))?;
        if rgba8.len() != expected {
            return Err(AssetError::InvalidData(format!(
                "RGBA8 byte length {} does not match {}x{} ({} expected)",
                rgba8.len(),
                width,
                height,
                expected
            )));
        }
        Ok(Self {
            width,
            height,
            rgba8,
        })
    }
}

/// Loads an image file from disk and converts it to RGBA8.
pub fn load_texture(path: impl AsRef<Path>) -> Result<LoadedTexture, AssetError> {
    let img = image::open(path.as_ref())?.to_rgba8();
    let (width, height) = img.dimensions();
    Ok(LoadedTexture {
        width,
        height,
        rgba8: img.into_raw(),
    })
}

/// Decodes an encoded image byte buffer (PNG/JPEG) to RGBA8.
pub fn load_texture_from_bytes(bytes: &[u8]) -> Result<LoadedTexture, AssetError> {
    let img = image::load_from_memory(bytes)?.to_rgba8();
    let (width, height) = img.dimensions();
    Ok(LoadedTexture {
        width,
        height,
        rgba8: img.into_raw(),
    })
}

/// Returns a 1x1 opaque white RGBA8 fallback texture.
pub fn white_1x1() -> LoadedTexture {
    LoadedTexture {
        width: 1,
        height: 1,
        rgba8: vec![255, 255, 255, 255],
    }
}

/// Returns a 1x1 tangent-space flat normal map `(0.5, 0.5, 1.0)`.
pub fn flat_normal_1x1() -> LoadedTexture {
    LoadedTexture {
        width: 1,
        height: 1,
        rgba8: vec![128, 128, 255, 255],
    }
}

/// Generates a square `size x size` magenta/charcoal diagnostic checkerboard texture.
pub fn checkerboard(size: u32) -> LoadedTexture {
    let size = size.max(2);
    let tile = (size / 8).max(1);
    let mut rgba8 = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let even = ((x / tile) + (y / tile)) % 2 == 0;
            if even {
                rgba8.extend_from_slice(&[230, 50, 200, 255]);
            } else {
                rgba8.extend_from_slice(&[35, 35, 42, 255]);
            }
        }
    }
    LoadedTexture {
        width: size,
        height: size,
        rgba8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn procedural_fallbacks_have_valid_sizes() {
        let w = white_1x1();
        assert_eq!(w.rgba8, vec![255, 255, 255, 255]);

        let n = flat_normal_1x1();
        assert_eq!(n.rgba8, vec![128, 128, 255, 255]);

        let cb = checkerboard(16);
        assert_eq!(cb.width, 16);
        assert_eq!(cb.height, 16);
        assert_eq!(cb.rgba8.len(), 16 * 16 * 4);
    }
}
