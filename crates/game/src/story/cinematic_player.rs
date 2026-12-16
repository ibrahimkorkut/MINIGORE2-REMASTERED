//! Pure-Rust MGCV0001 streaming cinematic video player for Story Mode cutscenes.
//!
//! Reads `.mgcv` indexed MJPEG streams (`assets/cinematics/ch0{1..7}_{intro,boss,victory}.mgcv`),
//! synchronously decodes the initial frame on load so smoke tests and frame-0 never flash blank,
//! and streams subsequent frames via a coalescing background decode thread into one reusable
//! `egui::TextureHandle`.

use crate::story::StoryBeat;
use anyhow::{bail, Context};
use image::ImageFormat;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

pub const MGCV_MAGIC: &[u8; 8] = b"MGCV0001";
const HEADER_SIZE: usize = 28;
const INDEX_ENTRY_SIZE: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MgcvHeader {
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub frame_count: u32,
    pub loop_start: u32,
}

#[derive(Debug, Clone, Copy)]
struct FrameSpan {
    offset: usize,
    length: usize,
}

pub fn cinematic_clip_path(chapter_idx: usize, beat: StoryBeat) -> PathBuf {
    let ch_num = chapter_idx.min(6) + 1;
    PathBuf::from(format!("assets/cinematics/ch{ch_num:02}_{}.mgcv", beat.clip_slug()))
}

fn parse_mgcv_container(bytes: &[u8]) -> anyhow::Result<(MgcvHeader, Vec<FrameSpan>)> {
    if bytes.len() < HEADER_SIZE {
        bail!("MGCV file too small ({} bytes)", bytes.len());
    }
    if &bytes[0..8] != MGCV_MAGIC {
        bail!("Invalid MGCV magic header");
    }
    let width = u32::from_le_bytes(bytes[8..12].try_into()?);
    let height = u32::from_le_bytes(bytes[12..16].try_into()?);
    let fps = f32::from_le_bytes(bytes[16..20].try_into()?);
    let frame_count = u32::from_le_bytes(bytes[20..24].try_into()?);
    let loop_start = u32::from_le_bytes(bytes[24..28].try_into()?);

    if width == 0 || height == 0 || frame_count == 0 || !fps.is_finite() || fps <= 0.0 {
        bail!("Invalid MGCV dimensions or timing: {width}x{height} @ {fps}fps, frames={frame_count}");
    }

    let table_bytes = (frame_count as usize)
        .checked_mul(INDEX_ENTRY_SIZE)
        .context("MGCV index overflow")?;
    if bytes.len() < HEADER_SIZE + table_bytes {
        bail!("Truncated MGCV index table");
    }

    let mut spans = Vec::with_capacity(frame_count as usize);
    for i in 0..frame_count as usize {
        let base = HEADER_SIZE + i * INDEX_ENTRY_SIZE;
        let offset = u64::from_le_bytes(bytes[base..base + 8].try_into()?) as usize;
        let length = u32::from_le_bytes(bytes[base + 8..base + 12].try_into()?) as usize;
        let end = offset.checked_add(length).context("MGCV frame span overflow")?;
        if end > bytes.len() || length == 0 {
            bail!("MGCV frame {i} out of bounds ({offset}..{end} vs {})", bytes.len());
        }
        spans.push(FrameSpan { offset, length });
    }

    Ok((
        MgcvHeader {
            width,
            height,
            fps,
            frame_count,
            loop_start: loop_start.min(frame_count.saturating_sub(1)),
        },
        spans,
    ))
}

fn decode_jpeg_to_color_image(jpeg_bytes: &[u8]) -> anyhow::Result<egui::ColorImage> {
    let img = image::load_from_memory_with_format(jpeg_bytes, ImageFormat::Jpeg)
        .context("Failed to decode MGCV JPEG frame")?;
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

pub fn validate_mgcv_file(path: &Path) -> anyhow::Result<MgcvHeader> {
    let bytes = fs::read(path).with_context(|| format!("Failed to read {}", path.display()))?;
    let (hdr, spans) = parse_mgcv_container(&bytes)?;
    if hdr.frame_count < 24 {
        bail!("MGCV clip {} has too few frames ({})", path.display(), hdr.frame_count);
    }
    let f0 = spans[0];
    let _ = decode_jpeg_to_color_image(&bytes[f0.offset..f0.offset + f0.length])
        .with_context(|| format!("Corrupt frame 0 in {}", path.display()))?;
    let mid = spans[spans.len() / 2];
    let _ = decode_jpeg_to_color_image(&bytes[mid.offset..mid.offset + mid.length])
        .with_context(|| format!("Corrupt midpoint frame in {}", path.display()))?;
    Ok(hdr)
}

enum DecodeMsg {
    Request(usize),
    Stop,
}

pub struct CutsceneVideoPlayer {
    header: MgcvHeader,
    texture: Option<egui::TextureHandle>,
    pending_initial: Option<egui::ColorImage>,
    displayed_frame: Option<usize>,
    last_requested_frame: Option<usize>,
    req_tx: mpsc::Sender<DecodeMsg>,
    res_rx: mpsc::Receiver<(usize, egui::ColorImage)>,
    worker: Option<JoinHandle<()>>,
}

impl CutsceneVideoPlayer {
    /// Opens an `.mgcv` clip if present on disk. Missing clips return `Ok(None)` cleanly.
    pub fn open_optional(path: &Path, initial_elapsed_secs: f32) -> anyhow::Result<Option<Self>> {
        if !path.is_file() {
            return Ok(None);
        }
        let bytes = Arc::new(fs::read(path).with_context(|| format!("Failed reading {}", path.display()))?);
        let (header, spans) = parse_mgcv_container(&bytes)?;
        let initial_idx = frame_index_for_header(&header, initial_elapsed_secs);
        let span = spans[initial_idx];
        let initial_img = decode_jpeg_to_color_image(&bytes[span.offset..span.offset + span.length])?;

        let (req_tx, req_rx) = mpsc::channel::<DecodeMsg>();
        let (res_tx, res_rx) = mpsc::channel::<(usize, egui::ColorImage)>();
        let worker_bytes = Arc::clone(&bytes);
        let worker_spans = spans;

        let worker = thread::Builder::new()
            .name("mgcv-decoder".to_string())
            .spawn(move || {
                while let Ok(msg) = req_rx.recv() {
                    let mut target = match msg {
                        DecodeMsg::Request(idx) => idx,
                        DecodeMsg::Stop => break,
                    };
                    let mut should_stop = false;
                    while let Ok(newer) = req_rx.try_recv() {
                        match newer {
                            DecodeMsg::Request(idx) => target = idx,
                            DecodeMsg::Stop => {
                                should_stop = true;
                                break;
                            }
                        }
                    }
                    if should_stop {
                        break;
                    }
                    if let Some(sp) = worker_spans.get(target) {
                        if let Ok(img) = decode_jpeg_to_color_image(
                            &worker_bytes[sp.offset..sp.offset + sp.length],
                        ) {
                            if res_tx.send((target, img)).is_err() {
                                break;
                            }
                        }
                    }
                }
            })
            .context("Failed to spawn MGCV decode thread")?;

        Ok(Some(Self {
            header,
            texture: None,
            pending_initial: Some(initial_img),
            displayed_frame: Some(initial_idx),
            last_requested_frame: Some(initial_idx),
            req_tx,
            res_rx,
            worker: Some(worker),
        }))
    }

    pub fn header(&self) -> MgcvHeader {
        self.header
    }

    pub fn frame_index_for_time(&self, elapsed_secs: f32) -> usize {
        frame_index_for_header(&self.header, elapsed_secs)
    }

    /// Uploads any newly decoded frame to GPU and returns `(TextureId, [width, height])`.
    pub fn update(&mut self, ctx: &egui::Context, elapsed_secs: f32) -> Option<(egui::TextureId, [f32; 2])> {
        if let Some(img) = self.pending_initial.take() {
            self.upload_image(ctx, img);
        }

        let mut latest: Option<(usize, egui::ColorImage)> = None;
        while let Ok(pair) = self.res_rx.try_recv() {
            latest = Some(pair);
        }
        if let Some((idx, img)) = latest {
            self.displayed_frame = Some(idx);
            self.upload_image(ctx, img);
        }

        let desired = self.frame_index_for_time(elapsed_secs);
        if self.last_requested_frame != Some(desired) && self.displayed_frame != Some(desired) {
            let _ = self.req_tx.send(DecodeMsg::Request(desired));
            self.last_requested_frame = Some(desired);
        }

        self.texture
            .as_ref()
            .map(|t| (t.id(), [self.header.width as f32, self.header.height as f32]))
    }

    fn upload_image(&mut self, ctx: &egui::Context, img: egui::ColorImage) {
        if let Some(ref mut handle) = self.texture {
            handle.set(img, egui::TextureOptions::LINEAR);
        } else {
            self.texture = Some(ctx.load_texture(
                "cutscene_blender_vfx_frame",
                img,
                egui::TextureOptions::LINEAR,
            ));
        }
    }
}

impl Drop for CutsceneVideoPlayer {
    fn drop(&mut self) {
        let _ = self.req_tx.send(DecodeMsg::Stop);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

pub fn frame_index_for_header(header: &MgcvHeader, elapsed_secs: f32) -> usize {
    let total = header.frame_count as usize;
    if total == 0 {
        return 0;
    }
    let raw = (elapsed_secs.max(0.0) * header.fps).floor() as usize;
    if raw < total {
        return raw;
    }
    let loop_start = (header.loop_start as usize).min(total.saturating_sub(1));
    let loop_len = (total - loop_start).max(1);
    loop_start + ((raw - loop_start) % loop_len)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::jpeg::JpegEncoder;
    use image::{Rgb, RgbImage};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn encode_test_mgcv(width: u32, height: u32, fps: f32, count: u32, loop_start: u32) -> Vec<u8> {
        let mut blobs = Vec::with_capacity(count as usize);
        for idx in 0..count {
            let mut img = RgbImage::new(width, height);
            for p in img.pixels_mut() {
                *p = Rgb([(idx * 9) as u8, 120, 210]);
            }
            let mut jpeg = Vec::new();
            let mut enc = JpegEncoder::new_with_quality(&mut jpeg, 85);
            enc.encode_image(&img).unwrap();
            blobs.push(jpeg);
        }

        let index_size = blobs.len() * INDEX_ENTRY_SIZE;
        let mut cursor = (HEADER_SIZE + index_size) as u64;
        let mut out = Vec::new();
        out.extend_from_slice(MGCV_MAGIC);
        out.extend_from_slice(&width.to_le_bytes());
        out.extend_from_slice(&height.to_le_bytes());
        out.extend_from_slice(&fps.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&loop_start.to_le_bytes());
        for blob in &blobs {
            out.extend_from_slice(&cursor.to_le_bytes());
            out.extend_from_slice(&(blob.len() as u32).to_le_bytes());
            cursor += blob.len() as u64;
        }
        for blob in &blobs {
            out.extend_from_slice(blob);
        }
        out
    }

    #[test]
    fn mgcv_roundtrip_validation_and_loop_math() {
        let bytes = encode_test_mgcv(64, 24, 24.0, 28, 4);
        let uniq = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let tmp = std::env::temp_dir().join(format!("mgcv_test_{uniq}.mgcv"));
        fs::write(&tmp, &bytes).unwrap();

        let hdr = validate_mgcv_file(&tmp).expect("valid mgcv");
        assert_eq!(hdr.width, 64);
        assert_eq!(hdr.height, 24);
        assert_eq!(hdr.frame_count, 28);
        assert_eq!(hdr.loop_start, 4);

        assert_eq!(frame_index_for_header(&hdr, 0.0), 0);
        assert_eq!(frame_index_for_header(&hdr, 0.5), 12);
        // Frame 28 wraps back to loop_start (4)
        assert_eq!(frame_index_for_header(&hdr, 28.0 / 24.0 + 0.001), 4);

        let player = CutsceneVideoPlayer::open_optional(&tmp, 0.25)
            .expect("open")
            .expect("some");
        assert_eq!(player.header().frame_count, 28);
        assert_eq!(player.frame_index_for_time(0.25), 6);

        drop(player);
        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn missing_mgcv_returns_none_cleanly() {
        let res = CutsceneVideoPlayer::open_optional(Path::new("assets/cinematics/does_not_exist.mgcv"), 0.0);
        assert!(res.is_ok());
        assert!(res.unwrap().is_none());
    }
}
