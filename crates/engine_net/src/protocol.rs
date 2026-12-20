//! Wire messages, snapshots, and Room Code encoding for 2-4 player iroh P2P co-op.

use anyhow::{bail, Context};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

pub const MAX_COOP_PLAYERS: usize = 4;
pub const ALPN: &[u8] = b"minigore2/coop/1";
pub const SHORT_CODE_LEN: usize = 5;
const SHORT_CODE_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
const SHORT_CODE_DOMAIN: &str = "minigore2-remastered-room-v1:";
const ROOM_PREFIX: &str = "MG2-";
const MAX_PACKET_BYTES: usize = 512 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum NetMode {
    #[default]
    Campaign,
    Endless,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetLobbyPlayer {
    pub peer_id: u8,
    pub name: String,
    pub hero_idx: u8,
    pub weapon_idx: u8,
    pub ready: bool,
    pub connected: bool,
    pub ping_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NetLobbyState {
    pub room_code: String,
    pub biome_idx: u8,
    pub mode: NetMode,
    pub match_started: bool,
    pub players: Vec<NetLobbyPlayer>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct NetPlayerInput {
    pub seq: u32,
    pub move_axis: [f32; 2],
    pub aim_world: [f32; 3],
    pub fire_held: bool,
    pub dash_pressed: bool,
    pub rage_pressed: bool,
    pub reload_pressed: bool,
    pub revive_held: bool,
    pub weapon_idx: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetPlayerState {
    pub peer_id: u8,
    pub name: String,
    pub hero_idx: u8,
    pub weapon_idx: u8,
    pub pos: [f32; 3],
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub armor: f32,
    pub clovers: u8,
    pub raging: bool,
    pub downed: bool,
    pub downed_timer: f32,
    pub revive_progress: f32,
    pub dead: bool,
    pub mag_ammo: u32,
    pub reserve_ammo: u32,
    pub anim_id: u8,
    pub anim_time: f32,
    pub hit_flash: f32,
    pub ping_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetZombieState {
    pub id: u32,
    pub kind_idx: u8,
    pub pos: [f32; 3],
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub dead: bool,
    pub death_timer: f32,
    pub hit_flash: f32,
    pub anim_id: u8,
    pub anim_time: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetBossState {
    pub id: u32,
    pub kind_idx: u8,
    pub pos: [f32; 3],
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub enraged: bool,
    pub dead: bool,
    pub hit_flash: f32,
    pub anim_id: u8,
    pub anim_time: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetProjectileState {
    pub id: u32,
    pub owner_enemy: bool,
    pub is_grenade: bool,
    pub kind_idx: u8,
    pub pos: [f32; 3],
    pub color: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetBarrelState {
    pub id: u32,
    pub pos: [f32; 3],
    pub exploded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetLootState {
    pub id: u32,
    pub kind_idx: u8,
    pub pos: [f32; 3],
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum NetVfxHint {
    MuzzleFlash {
        pos: [f32; 3],
        dir: [f32; 3],
        color: [f32; 3],
    },
    Explosion {
        pos: [f32; 3],
        radius: f32,
    },
    BloodBurst {
        pos: [f32; 3],
        count: u8,
        scale: f32,
    },
    BloodDecal {
        pos: [f32; 3],
        scale: f32,
    },
    HitSpark {
        pos: [f32; 3],
    },
    PlayerHit,
    BossRoar,
    Pickup,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetWorldSnapshot {
    pub tick: u64,
    pub mode: NetMode,
    pub biome_idx: u8,
    pub mission_status: u8,
    pub current_wave: u32,
    pub target_waves: u32,
    pub current_kills: u32,
    pub target_kills: u32,
    pub score: u64,
    pub gold_earned: u32,
    pub screen_shake: f32,
    pub players: Vec<NetPlayerState>,
    pub zombies: Vec<NetZombieState>,
    pub bosses: Vec<NetBossState>,
    pub projectiles: Vec<NetProjectileState>,
    pub barrels: Vec<NetBarrelState>,
    pub loots: Vec<NetLootState>,
    pub vfx: Vec<NetVfxHint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NetMessage {
    ClientHello {
        name: String,
        hero_idx: u8,
        weapon_idx: u8,
    },
    Welcome {
        peer_id: u8,
        lobby: NetLobbyState,
    },
    LobbyUpdate(NetLobbyState),
    ClientReady {
        hero_idx: u8,
        weapon_idx: u8,
        ready: bool,
    },
    StartMatch {
        biome_idx: u8,
        mode: NetMode,
    },
    ClientInput(NetPlayerInput),
    WorldSnapshot(NetWorldSnapshot),
    ReturnToLobby,
    Ping(u64),
    Pong(u64),
    RejectFull,
}

pub fn encode_packet(msg: &NetMessage) -> anyhow::Result<Vec<u8>> {
    let payload = bincode::serialize(msg).context("bincode serialize NetMessage")?;
    if payload.len() > MAX_PACKET_BYTES {
        bail!("packet exceeds max bytes: {}", payload.len());
    }
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&payload);
    Ok(out)
}

pub fn decode_packet(payload: &[u8]) -> anyhow::Result<NetMessage> {
    if payload.len() > MAX_PACKET_BYTES {
        bail!("packet exceeds max bytes: {}", payload.len());
    }
    bincode::deserialize(payload).context("bincode deserialize NetMessage")
}

/// Generates a random 5-character unambiguous co-op room code (e.g. `K7M9P`).
pub fn generate_short_room_code() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let mut out = String::with_capacity(SHORT_CODE_LEN);
    for _ in 0..SHORT_CODE_LEN {
        let idx = rng.gen_range(0..SHORT_CODE_ALPHABET.len());
        out.push(SHORT_CODE_ALPHABET[idx] as char);
    }
    out
}

/// Normalizes a 5-character room code (case-insensitive, optional `MG2-` prefix, spaces/hyphens stripped).
pub fn normalize_short_room_code(input: &str) -> Option<String> {
    let mut s = input.trim().to_ascii_uppercase();
    if let Some(rest) = s.strip_prefix(ROOM_PREFIX) {
        s = rest.to_string();
    }
    let clean: String = s
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && *c != '-')
        .collect();
    if clean.len() == SHORT_CODE_LEN
        && clean
            .bytes()
            .all(|b| SHORT_CODE_ALPHABET.contains(&b))
    {
        Some(clean)
    } else {
        None
    }
}

/// Deterministically derives an `iroh::SecretKey` from a valid 5-character room code.
pub fn derive_room_secret_key(short_code: &str) -> anyhow::Result<iroh::SecretKey> {
    let normalized = normalize_short_room_code(short_code)
        .ok_or_else(|| anyhow::anyhow!("Invalid 5-character room code"))?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(SHORT_CODE_DOMAIN.as_bytes());
    hasher.update(normalized.as_bytes());
    let bytes: [u8; 32] = *hasher.finalize().as_bytes();
    Ok(iroh::SecretKey::from_bytes(&bytes))
}

/// Deterministically derives the host `iroh::EndpointId` from a valid 5-character room code.
pub fn derive_room_endpoint_id(short_code: &str) -> anyhow::Result<iroh::EndpointId> {
    Ok(derive_room_secret_key(short_code)?.public())
}

/// Encodes an `iroh::EndpointAddr` into a copy-pasteable `MG2-...` Room Code.
pub fn encode_room_code(addr: &iroh::EndpointAddr) -> anyhow::Result<String> {
    let json = serde_json::to_vec(addr).context("serialize iroh::EndpointAddr")?;
    Ok(format!("{ROOM_PREFIX}{}", b64url_encode(&json)))
}

/// Decodes a 5-character short Room Code, a legacy `MG2-...` Room Code, or a raw `iroh::EndpointId`.
pub fn decode_room_code(code: &str) -> anyhow::Result<iroh::EndpointAddr> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        bail!("Room Code is empty");
    }
    if let Some(short) = normalize_short_room_code(trimmed) {
        return Ok(iroh::EndpointAddr::from(derive_room_endpoint_id(&short)?));
    }
    if let Some(body) = trimmed.strip_prefix(ROOM_PREFIX) {
        let bytes = b64url_decode(body).context("invalid base64url in Room Code")?;
        let addr: iroh::EndpointAddr =
            serde_json::from_slice(&bytes).context("invalid EndpointAddr JSON in Room Code")?;
        return Ok(addr);
    }
    let id = iroh::EndpointId::from_str(trimmed).context("invalid Room Code or EndpointId")?;
    Ok(iroh::EndpointAddr::from(id))
}

const B64_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn b64url_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() * 4).div_ceil(3));
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i];
        let b1 = if i + 1 < data.len() { data[i + 1] } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] } else { 0 };

        out.push(B64_ALPHABET[(b0 >> 2) as usize] as char);
        out.push(B64_ALPHABET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < data.len() {
            out.push(B64_ALPHABET[(((b1 & 0x0F) << 2) | (b2 >> 6)) as usize] as char);
        }
        if i + 2 < data.len() {
            out.push(B64_ALPHABET[(b2 & 0x3F) as usize] as char);
        }
        i += 3;
    }
    out
}

fn b64url_val(b: u8) -> anyhow::Result<u8> {
    match b {
        b'A'..=b'Z' => Ok(b - b'A'),
        b'a'..=b'z' => Ok(b - b'a' + 26),
        b'0'..=b'9' => Ok(b - b'0' + 52),
        b'-' | b'+' => Ok(62),
        b'_' | b'/' => Ok(63),
        _ => bail!("invalid base64url char: {}", b as char),
    }
}

fn b64url_decode(s: &str) -> anyhow::Result<Vec<u8>> {
    let bytes: Vec<u8> = s
        .bytes()
        .filter(|&c| !c.is_ascii_whitespace() && c != b'=')
        .collect();
    if bytes.len() % 4 == 1 {
        bail!("invalid base64url length");
    }
    let mut out = Vec::with_capacity((bytes.len() * 3) / 4);
    let mut i = 0;
    while i < bytes.len() {
        let c0 = b64url_val(bytes[i])?;
        let c1 = b64url_val(bytes[i + 1])?;
        out.push((c0 << 2) | (c1 >> 4));
        if i + 2 < bytes.len() {
            let c2 = b64url_val(bytes[i + 2])?;
            out.push((c1 << 4) | (c2 >> 2));
            if i + 3 < bytes.len() {
                let c3 = b64url_val(bytes[i + 3])?;
                out.push((c2 << 6) | c3);
            }
        }
        i += 4;
    }
    Ok(out)
}
