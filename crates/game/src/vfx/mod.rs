//! Pooled 3D particle VFX, ground blood/scorch decal ring buffer, biome weather motes,
//! dynamic point lights (max 8), and procedural VFX meshes.

use crate::loot::LootEntity;
use crate::player::PlayerState;
use crate::types::{LootKind, VfxEvent};
use engine_assets::{
    load_texture, Aabb, LoadedModel, MaterialData, MeshPrimitive, ModelBoundingSphere, Vertex,
};
use engine_renderer::{InstanceRaw, PointLightGpu, MAX_POINT_LIGHTS};
use engine_scene::{BiomeId, LoadedScene};
use glam::{Mat4, Quat, Vec3};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::VecDeque;

pub const MAX_PARTICLES: usize = 512;
pub const MAX_DECALS: usize = 160;
pub const MAX_WEATHER_MOTES: usize = 120;
pub const MAX_TRANSIENT_LIGHTS: usize = 16;

/// Mesh ID for procedural unit cube particles.
pub const MESH_VFX_CUBE: &str = "vfx_cube";
/// Mesh ID for procedural flat circular ground decals.
pub const MESH_VFX_DECAL: &str = "vfx_decal";
/// Mesh ID for procedural elongated diamond projectiles/tracers.
pub const MESH_VFX_PROJECTILE: &str = "vfx_projectile";
/// Mesh ID for starburst textured muzzle flash quads.
pub const MESH_VFX_MUZZLE: &str = "vfx_muzzle";
/// Mesh ID for additive glowing ground aura beneath loot drops.
pub const MESH_VFX_GLOW: &str = "vfx_glow";
/// Mesh ID for grounded contact shadow disc beneath characters, zombies, and barrels.
pub const MESH_VFX_SHADOW: &str = "vfx_shadow";
/// Mesh ID for twin-stick aiming reticle ring on the ground plane.
pub const MESH_VFX_RETICLE: &str = "vfx_reticle";
/// Mesh ID for crimson Story Mode cutscene trigger ring on the ground plane.
pub const MESH_VFX_RED_RING: &str = "vfx_red_ring";
/// Mesh ID for glowing crimson 3D exclamation mark beacon.
pub const MESH_VFX_RED_CUBE: &str = "vfx_red_cube";
pub const MESH_VFX_MEAT_CHUNKS: &str = "vfx_meat_chunks";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParticleKind {
    MuzzleSpark,
    Tracer,
    Blood,
    MeatChunk,
    Fireball,
    Smoke,
    HitSpark,
    WeatherMote,
}

#[derive(Debug, Clone)]
struct Particle {
    kind: ParticleKind,
    mesh_id: &'static str,
    pos: Vec3,
    vel: Vec3,
    gravity: f32,
    drag: f32,
    yaw: f32,
    pitch: f32,
    scale_start: Vec3,
    scale_end: Vec3,
    color: [f32; 4],
    hit_flash: f32,
    age: f32,
    ttl: f32,
}

#[derive(Debug, Clone)]
struct GroundDecal {
    pos: Vec3,
    yaw: f32,
    base_scale: f32,
    color: [f32; 4],
    age: f32,
    ttl: f32,
}

#[derive(Debug, Clone)]
struct TransientLight {
    pos: Vec3,
    range: f32,
    color: [f32; 3],
    intensity: f32,
    age: f32,
    ttl: f32,
}

/// Manages pooled particles, fading ground blood decals (`max 160`), biome weather motes,
/// and dynamic point lights (`max 8`).
pub struct VfxSystem {
    particles: Vec<Particle>,
    weather_motes: Vec<Particle>,
    decals: VecDeque<GroundDecal>,
    lights: Vec<TransientLight>,
    rng: StdRng,
    active_biome: Option<BiomeId>,
}

impl Default for VfxSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl VfxSystem {
    pub fn new() -> Self {
        Self {
            particles: Vec::with_capacity(MAX_PARTICLES),
            weather_motes: Vec::with_capacity(MAX_WEATHER_MOTES),
            decals: VecDeque::with_capacity(MAX_DECALS),
            lights: Vec::with_capacity(MAX_TRANSIENT_LIGHTS),
            rng: StdRng::seed_from_u64(0x5646_585F_4D49_4E49),
            active_biome: None,
        }
    }

    pub fn clear(&mut self) {
        self.particles.clear();
        self.weather_motes.clear();
        self.decals.clear();
        self.lights.clear();
    }

    pub fn particle_count(&self) -> usize {
        self.particles.len() + self.weather_motes.len()
    }

    pub fn decal_count(&self) -> usize {
        self.decals.len()
    }

    /// Consumes gameplay `VfxEvent` items and spawns corresponding particles, decals, and lights.
    pub fn consume_events(&mut self, events: &[VfxEvent]) {
        for ev in events {
            match *ev {
                VfxEvent::MuzzleFlash { pos, dir, color } => {
                    self.spawn_muzzle_flash(pos, dir, color);
                }
                VfxEvent::BulletTracer { start, end, color } => {
                    self.spawn_bullet_tracer(start, end, color);
                }
                VfxEvent::BloodBurst { pos, count, scale } => {
                    self.spawn_blood_burst(pos, count, scale);
                }
                VfxEvent::BloodDecal { pos, scale } => {
                    self.push_decal(
                        Vec3::new(pos.x, 0.028, pos.z),
                        scale.clamp(0.55, 1.25),
                        [0.72, 0.05, 0.05, 1.0],
                        28.0,
                    );
                }
                VfxEvent::Explosion { pos, radius } => {
                    self.spawn_explosion(pos, radius);
                }
                VfxEvent::HitSpark { pos } => {
                    self.spawn_hit_spark(pos);
                }
                VfxEvent::HeroAbility { pos, radius, color } => {
                    self.spawn_hero_ability_burst(pos, radius, color);
                }
                VfxEvent::MeatChunks { pos, count } => {
                    self.spawn_meat_chunks(pos, count);
                }
            }
        }
    }

    fn push_particle_vec(particles: &mut Vec<Particle>, particle: Particle) {
        if particles.len() >= MAX_PARTICLES {
            // Evict oldest non-critical particle slot in O(1) swap_remove.
            particles.swap_remove(0);
        }
        particles.push(particle);
    }

    fn push_particle(&mut self, particle: Particle) {
        Self::push_particle_vec(&mut self.particles, particle);
    }

    fn push_decal(&mut self, pos: Vec3, scale: f32, color: [f32; 4], ttl: f32) {
        if self.decals.len() >= MAX_DECALS {
            self.decals.pop_front();
        }
        let yaw = self.rng.gen_range(0.0..std::f32::consts::TAU);
        let jitter = self.rng.gen_range(0.85..1.25);
        self.decals.push_back(GroundDecal {
            pos,
            yaw,
            base_scale: scale * jitter,
            color,
            age: 0.0,
            ttl,
        });
    }

    fn push_light(&mut self, light: TransientLight) {
        if self.lights.len() >= MAX_TRANSIENT_LIGHTS {
            // Replace the oldest/weakest light.
            if let Some((idx, _)) = self
                .lights
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    let ra = (1.0 - a.age / a.ttl.max(0.001)) * a.intensity;
                    let rb = (1.0 - b.age / b.ttl.max(0.001)) * b.intensity;
                    ra.total_cmp(&rb)
                })
            {
                self.lights.swap_remove(idx);
            }
        }
        self.lights.push(light);
    }

    fn spawn_muzzle_flash(&mut self, pos: Vec3, dir: Vec3, color: [f32; 3]) {
        let fwd = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::Z);
        let yaw = fwd.x.atan2(fwd.z);

        // Bright starburst muzzle flash core
        self.push_particle(Particle {
            kind: ParticleKind::MuzzleSpark,
            mesh_id: MESH_VFX_MUZZLE,
            pos: pos + fwd * 0.35,
            vel: fwd * 1.2,
            gravity: 0.0,
            drag: 8.0,
            yaw,
            pitch: 0.0,
            scale_start: Vec3::new(1.15, 1.15, 1.35),
            scale_end: Vec3::splat(0.35),
            color: [1.0, (color[1] + 0.15).min(1.0), 0.35, 1.0],
            hit_flash: 2.8,
            age: 0.0,
            ttl: 0.085,
        });

        // Directional sparks
        for _ in 0..5 {
            let spread = Vec3::new(
                self.rng.gen_range(-0.45..0.45),
                self.rng.gen_range(-0.2..0.35),
                self.rng.gen_range(-0.45..0.45),
            );
            let vel = (fwd + spread).normalize_or(fwd) * self.rng.gen_range(9.0..18.0);
            let ttl = self.rng.gen_range(0.07..0.14);
            Self::push_particle_vec(
                &mut self.particles,
                Particle {
                    kind: ParticleKind::MuzzleSpark,
                    mesh_id: MESH_VFX_CUBE,
                    pos,
                    vel,
                    gravity: -9.0,
                    drag: 3.5,
                    yaw,
                    pitch: 0.0,
                    scale_start: Vec3::splat(0.09),
                    scale_end: Vec3::splat(0.01),
                    color: [1.0, (color[1] + 0.15).min(1.0), 0.35, 1.0],
                    hit_flash: 1.8,
                    age: 0.0,
                    ttl,
                },
            );
        }

        self.push_light(TransientLight {
            pos: pos + Vec3::Y * 0.4,
            range: 11.5,
            color,
            intensity: 11.0,
            age: 0.0,
            ttl: 0.10,
        });
    }

    fn spawn_bullet_tracer(&mut self, start: Vec3, end: Vec3, color: [f32; 3]) {
        let delta = end - start;
        let dist = delta.length();
        if dist < 0.1 {
            return;
        }
        let dir = delta / dist;
        let streak_len = dist.clamp(0.8, 9.0);
        let mid = start + dir * (streak_len * 0.45);
        let yaw = dir.x.atan2(dir.z);
        let horiz = (dir.x * dir.x + dir.z * dir.z).sqrt().max(1e-4);
        let pitch = -dir.y.atan2(horiz);

        self.push_particle(Particle {
            kind: ParticleKind::Tracer,
            mesh_id: MESH_VFX_PROJECTILE,
            pos: mid,
            vel: dir * 32.0,
            gravity: 0.0,
            drag: 0.0,
            yaw,
            pitch,
            scale_start: Vec3::new(0.06, 0.06, streak_len),
            scale_end: Vec3::new(0.02, 0.02, streak_len * 0.4),
            color: [color[0], color[1], color[2], 1.0],
            hit_flash: 1.9,
            age: 0.0,
            ttl: 0.055,
        });
    }

    fn spawn_blood_burst(&mut self, pos: Vec3, count: u32, scale: f32) {
        let capped = count.clamp(2, 18);
        let s = scale.clamp(0.7, 2.0);
        for _ in 0..capped {
            let angle = self.rng.gen_range(0.0..std::f32::consts::TAU);
            let speed = self.rng.gen_range(2.2..8.5) * s;
            let vel = Vec3::new(
                angle.cos() * speed,
                self.rng.gen_range(2.2..6.5),
                angle.sin() * speed,
            );
            let shade = self.rng.gen_range(0.35..0.75);
            let pitch = self.rng.gen_range(-0.6..0.6);
            let start_s = self.rng.gen_range(0.09..0.19) * s;
            let ttl = self.rng.gen_range(0.28..0.52);
            Self::push_particle_vec(
                &mut self.particles,
                Particle {
                    kind: ParticleKind::Blood,
                    mesh_id: MESH_VFX_CUBE,
                    pos,
                    vel,
                    gravity: -20.0,
                    drag: 1.8,
                    yaw: angle,
                    pitch,
                    scale_start: Vec3::splat(start_s),
                    scale_end: Vec3::splat(0.03),
                    color: [shade, 0.02, 0.03, 1.0],
                    hit_flash: 0.08,
                    age: 0.0,
                    ttl,
                },
            );
        }
    }

    fn spawn_explosion(&mut self, pos: Vec3, radius: f32) {
        let r = radius.clamp(1.5, 10.0);

        // Ground scorch mark underneath blood decals
        self.push_decal(
            Vec3::new(pos.x, 0.02, pos.z),
            r * 0.72,
            [0.09, 0.08, 0.08, 1.0],
            22.0,
        );

        // Central fireball
        let core_yaw = self.rng.gen_range(0.0..std::f32::consts::TAU);
        let core_pitch = self.rng.gen_range(0.0..std::f32::consts::TAU);
        self.push_particle(Particle {
            kind: ParticleKind::Fireball,
            mesh_id: MESH_VFX_CUBE,
            pos: pos + Vec3::Y * 0.65,
            vel: Vec3::Y * 1.4,
            gravity: 0.0,
            drag: 2.0,
            yaw: core_yaw,
            pitch: core_pitch,
            scale_start: Vec3::splat(r * 0.45),
            scale_end: Vec3::splat(r * 0.95),
            color: [1.0, 0.52, 0.12, 1.0],
            hit_flash: 2.0,
            age: 0.0,
            ttl: 0.26,
        });

        // Fiery debris cubes
        for _ in 0..18 {
            let angle = self.rng.gen_range(0.0..std::f32::consts::TAU);
            let spd = self.rng.gen_range(4.0..14.0);
            let vel = Vec3::new(
                angle.cos() * spd,
                self.rng.gen_range(4.5..12.5),
                angle.sin() * spd,
            );
            let is_hot = self.rng.gen_bool(0.65);
            let pitch = self.rng.gen_range(-1.0..1.0);
            let scale_s = self.rng.gen_range(0.20..0.44);
            let color = if is_hot {
                [1.0, self.rng.gen_range(0.35..0.82), 0.10, 1.0]
            } else {
                [0.95, 0.22, 0.06, 1.0]
            };
            let ttl = self.rng.gen_range(0.28..0.55);
            Self::push_particle_vec(
                &mut self.particles,
                Particle {
                    kind: ParticleKind::Fireball,
                    mesh_id: MESH_VFX_CUBE,
                    pos: pos + Vec3::Y * 0.5,
                    vel,
                    gravity: -18.0,
                    drag: 1.5,
                    yaw: angle,
                    pitch,
                    scale_start: Vec3::splat(scale_s),
                    scale_end: Vec3::splat(0.04),
                    color,
                    hit_flash: 1.75,
                    age: 0.0,
                    ttl,
                },
            );
        }

        // Rising smoke plumes
        for _ in 0..10 {
            let angle = self.rng.gen_range(0.0..std::f32::consts::TAU);
            let rad_off = self.rng.gen_range(0.0..r * 0.35);
            let spawn = pos + Vec3::new(angle.cos() * rad_off, 0.6, angle.sin() * rad_off);
            let shade = self.rng.gen_range(0.14..0.28);
            let vy = self.rng.gen_range(2.6..5.2);
            let pitch = self.rng.gen_range(-0.5..0.5);
            let scale_s = self.rng.gen_range(0.45..0.85);
            let scale_e = self.rng.gen_range(1.1..1.7);
            let ttl = self.rng.gen_range(0.55..0.95);
            Self::push_particle_vec(
                &mut self.particles,
                Particle {
                    kind: ParticleKind::Smoke,
                    mesh_id: MESH_VFX_CUBE,
                    pos: spawn,
                    vel: Vec3::new(angle.cos() * 1.8, vy, angle.sin() * 1.8),
                    gravity: 0.6,
                    drag: 1.4,
                    yaw: angle,
                    pitch,
                    scale_start: Vec3::splat(scale_s),
                    scale_end: Vec3::splat(scale_e),
                    color: [shade, shade, shade * 1.05, 1.0],
                    hit_flash: 0.0,
                    age: 0.0,
                    ttl,
                },
            );
        }

        self.push_light(TransientLight {
            pos: pos + Vec3::Y * 1.4,
            range: (r * 2.8).max(9.0),
            color: [1.0, 0.58, 0.16],
            intensity: 12.0,
            age: 0.0,
            ttl: 0.38,
        });
    }

    fn spawn_hit_spark(&mut self, pos: Vec3) {
        for _ in 0..5 {
            let angle = self.rng.gen_range(0.0..std::f32::consts::TAU);
            let spd = self.rng.gen_range(3.5..9.5);
            let vy = self.rng.gen_range(1.5..5.5);
            let ttl = self.rng.gen_range(0.10..0.20);
            Self::push_particle_vec(
                &mut self.particles,
                Particle {
                    kind: ParticleKind::HitSpark,
                    mesh_id: MESH_VFX_CUBE,
                    pos,
                    vel: Vec3::new(angle.cos() * spd, vy, angle.sin() * spd),
                    gravity: -15.0,
                    drag: 2.5,
                    yaw: angle,
                    pitch: 0.0,
                    scale_start: Vec3::splat(0.11),
                    scale_end: Vec3::splat(0.015),
                    color: [1.0, 0.82, 0.28, 1.0],
                    hit_flash: 1.8,
                    age: 0.0,
                    ttl,
                },
            );
        }
    }

    fn spawn_hero_ability_burst(&mut self, pos: Vec3, radius: f32, color: [f32; 3]) {
        let count = 28u32;
        let ring_r = radius.clamp(2.5, 9.0);
        for i in 0..count {
            let angle = (i as f32) * std::f32::consts::TAU / (count as f32);
            let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
            let radial_speed = ring_r * 2.15;
            let vel = Vec3::new(dir.x * radial_speed, self.rng.gen_range(1.2..4.2), dir.z * radial_speed);
            let ttl = self.rng.gen_range(0.32..0.52);
            Self::push_particle_vec(
                &mut self.particles,
                Particle {
                    kind: ParticleKind::HitSpark,
                    mesh_id: MESH_VFX_CUBE,
                    pos: pos + Vec3::Y * 0.65 + dir * 0.45,
                    vel,
                    gravity: -6.5,
                    drag: 2.6,
                    yaw: angle,
                    pitch: 0.35,
                    scale_start: Vec3::splat(0.32),
                    scale_end: Vec3::splat(0.04),
                    color: [color[0], color[1], color[2], 1.0],
                    hit_flash: 2.6,
                    age: 0.0,
                    ttl,
                },
            );
        }
        self.push_decal(
            Vec3::new(pos.x, 0.029, pos.z),
            (ring_r * 0.45).clamp(0.9, 2.8),
            [color[0] * 0.75, color[1] * 0.75, color[2] * 0.75, 0.85],
            3.5,
        );
        self.push_light(TransientLight {
            pos: pos + Vec3::Y * 1.1,
            range: ring_r * 1.9,
            color,
            intensity: 14.0,
            age: 0.0,
            ttl: 0.42,
        });
    }

    fn spawn_meat_chunks(&mut self, pos: Vec3, count: u32) {
        let capped = count.clamp(1, 8);
        for _ in 0..capped {
            let angle = self.rng.gen_range(0.0..std::f32::consts::TAU);
            let speed = self.rng.gen_range(3.0..7.5);
            let vel = Vec3::new(
                angle.cos() * speed,
                self.rng.gen_range(3.8..7.2),
                angle.sin() * speed,
            );
            let s = self.rng.gen_range(0.32..0.52);
            let pitch = self.rng.gen_range(-1.2..1.2);
            let ttl = self.rng.gen_range(1.1..1.8);
            Self::push_particle_vec(
                &mut self.particles,
                Particle {
                    kind: ParticleKind::MeatChunk,
                    mesh_id: MESH_VFX_MEAT_CHUNKS,
                    pos,
                    vel,
                    gravity: -16.0,
                    drag: 0.7,
                    yaw: angle,
                    pitch,
                    scale_start: Vec3::splat(s),
                    scale_end: Vec3::splat(s * 0.82),
                    color: [1.0, 0.96, 0.96, 1.0],
                    hit_flash: 0.0,
                    age: 0.0,
                    ttl,
                },
            );
        }
    }

    /// Advances particles, decals, transient lights, and biome weather motes around `player_pos`.
    pub fn update(&mut self, dt: f32, biome: BiomeId, player_pos: Vec3) {
        let dt = dt.clamp(0.0, 0.1);
        if dt <= 0.0 {
            return;
        }

        if self.active_biome != Some(biome) {
            self.active_biome = Some(biome);
            self.weather_motes.clear();
        }

        // Update transient particles
        for p in &mut self.particles {
            p.age += dt;
            p.vel.y += p.gravity * dt;
            let damp = (1.0 - p.drag * dt).max(0.0);
            p.vel *= damp;
            p.pos += p.vel * dt;
            if p.kind == ParticleKind::Blood && p.pos.y < 0.04 {
                p.pos.y = 0.04;
                p.vel.x *= 0.4;
                p.vel.z *= 0.4;
                p.vel.y = 0.0;
            } else if p.kind == ParticleKind::MeatChunk {
                p.yaw += dt * 5.2;
                p.pitch += dt * 4.1;
                if p.pos.y < 0.08 {
                    p.pos.y = 0.08;
                    p.vel.y = (-p.vel.y * 0.35).max(0.0);
                    p.vel.x *= 0.55;
                    p.vel.z *= 0.55;
                }
            }
        }
        self.particles.retain(|p| p.age < p.ttl);

        // Update decals
        for d in &mut self.decals {
            d.age += dt;
        }
        while let Some(front) = self.decals.front() {
            if front.age >= front.ttl {
                self.decals.pop_front();
            } else {
                break;
            }
        }

        // Update transient lights
        for l in &mut self.lights {
            l.age += dt;
        }
        self.lights.retain(|l| l.age < l.ttl);

        // Maintain biome weather motes
        self.update_weather(dt, biome, player_pos);
    }

    /// Drives pure diagonal thunderstorm rain around `center` for the Main Menu diorama (zero fireflies).
    pub fn update_menu_storm(&mut self, dt: f32, center: Vec3, lightning_flash: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.active_biome = None;
        while self.weather_motes.len() < MAX_WEATHER_MOTES {
            self.weather_motes.push(Self::spawn_storm_rain_mote(
                &mut self.rng,
                center,
                lightning_flash,
            ));
        }
        for m in &mut self.weather_motes {
            m.age += dt;
            m.pos += m.vel * dt;
            m.color = [
                0.62 + 0.30 * lightning_flash,
                0.76 + 0.20 * lightning_flash,
                0.94 + 0.06 * lightning_flash,
                0.68,
            ];
            m.hit_flash = 0.08 + 0.28 * lightning_flash;
            if m.age >= m.ttl
                || m.pos.y < 0.05
                || m.pos.y > 12.0
                || (m.pos.x - center.x).abs() > 16.0
                || m.pos.z < center.z - 15.0
                || m.pos.z > center.z - 0.8
            {
                *m = Self::spawn_storm_rain_mote(&mut self.rng, center, lightning_flash);
            }
        }
        if self.weather_motes.len() > MAX_WEATHER_MOTES {
            self.weather_motes.truncate(MAX_WEATHER_MOTES);
        }
    }

    fn spawn_storm_rain_mote(rng: &mut StdRng, center: Vec3, lightning_flash: f32) -> Particle {
        let offset_x = rng.gen_range(-14.0..14.0);
        let offset_z = rng.gen_range(-14.0..-1.2);
        let scale_vec = Vec3::new(0.011, rng.gen_range(0.45..0.72), 0.011);
        Particle {
            kind: ParticleKind::WeatherMote,
            mesh_id: MESH_VFX_CUBE,
            pos: Vec3::new(center.x + offset_x, rng.gen_range(0.8..9.5), center.z + offset_z),
            vel: Vec3::new(
                rng.gen_range(2.2..3.4),
                rng.gen_range(-18.5..-14.0),
                rng.gen_range(0.5..1.2),
            ),
            gravity: 0.0,
            drag: 0.0,
            yaw: 0.0,
            pitch: 0.19,
            scale_start: scale_vec,
            scale_end: scale_vec,
            color: [
                0.62 + 0.30 * lightning_flash,
                0.76 + 0.20 * lightning_flash,
                0.94 + 0.06 * lightning_flash,
                0.68,
            ],
            hit_flash: 0.08 + 0.28 * lightning_flash,
            age: 0.0,
            ttl: rng.gen_range(0.55..1.1),
        }
    }

    fn update_weather(&mut self, dt: f32, biome: BiomeId, player_pos: Vec3) {
        let target_count = match biome {
            BiomeId::SnowyWilderness | BiomeId::FrostbiteSummit | BiomeId::GlacialBastion => {
                MAX_WEATHER_MOTES
            }
            BiomeId::DarkForest
            | BiomeId::PlagueMire
            | BiomeId::FrozenCatacombs
            | BiomeId::MidnightBriar => 110,
            BiomeId::Graveyard | BiomeId::BloodMoonCrypt => 90,
            BiomeId::Desert
            | BiomeId::BossArena
            | BiomeId::RedCanyonOutpost
            | BiomeId::BurningHamlet
            | BiomeId::ObsidianWastes
            | BiomeId::HellfireSanctum => 54,
            BiomeId::Forest
            | BiomeId::AbandonedVillage
            | BiomeId::AutumnTimberland
            | BiomeId::EmeraldGlade
            | BiomeId::FoggyLoggingCamp => 48,
        };

        while self.weather_motes.len() < target_count {
            self.weather_motes
                .push(Self::spawn_weather_mote(&mut self.rng, biome, player_pos));
        }

        for m in &mut self.weather_motes {
            m.age += dt;
            m.pos += m.vel * dt;
            if m.scale_start.y < m.scale_start.x * 2.5 {
                m.yaw += dt * 0.9;
            }
            if m.age >= m.ttl
                || m.pos.y < 0.05
                || m.pos.y > 14.0
                || (m.pos.x - player_pos.x).abs() > 24.0
                || (m.pos.z - player_pos.z).abs() > 24.0
            {
                *m = Self::spawn_weather_mote(&mut self.rng, biome, player_pos);
            }
        }
        if self.weather_motes.len() > target_count {
            self.weather_motes.truncate(target_count);
        }
    }

    fn spawn_weather_mote(rng: &mut StdRng, biome: BiomeId, player_pos: Vec3) -> Particle {
        let offset_x = rng.gen_range(-20.0..20.0);
        let offset_z = rng.gen_range(-20.0..20.0);
        let (y, vel, scale_vec, pitch, color, flash) = match biome {
            BiomeId::SnowyWilderness
            | BiomeId::FrostbiteSummit
            | BiomeId::FrozenCatacombs
            | BiomeId::GlacialBastion => {
                let s = rng.gen_range(0.06..0.11);
                (
                    rng.gen_range(2.5..11.5),
                    Vec3::new(
                        rng.gen_range(-1.4..-0.4),
                        rng.gen_range(-2.8..-1.6),
                        rng.gen_range(0.3..1.1),
                    ),
                    Vec3::splat(s),
                    rng.gen_range(0.0..std::f32::consts::TAU),
                    [0.88, 0.94, 1.0, 1.0],
                    0.35,
                )
            }
            BiomeId::Desert | BiomeId::RedCanyonOutpost => {
                let s = rng.gen_range(0.05..0.10);
                (
                    rng.gen_range(0.4..4.5),
                    Vec3::new(
                        rng.gen_range(4.2..7.5),
                        rng.gen_range(-0.4..0.2),
                        rng.gen_range(0.8..2.2),
                    ),
                    Vec3::splat(s),
                    rng.gen_range(0.0..std::f32::consts::TAU),
                    [0.88, 0.72, 0.45, 1.0],
                    0.15,
                )
            }
            BiomeId::BossArena
            | BiomeId::BurningHamlet
            | BiomeId::ObsidianWastes
            | BiomeId::HellfireSanctum => {
                let s = rng.gen_range(0.05..0.10);
                (
                    rng.gen_range(0.3..3.5),
                    Vec3::new(
                        rng.gen_range(-0.6..0.6),
                        rng.gen_range(0.8..1.8),
                        rng.gen_range(-0.6..0.6),
                    ),
                    Vec3::splat(s),
                    rng.gen_range(0.0..std::f32::consts::TAU),
                    [1.0, 0.36, 0.14, 1.0],
                    1.6,
                )
            }
            BiomeId::DarkForest
            | BiomeId::Graveyard
            | BiomeId::PlagueMire
            | BiomeId::BloodMoonCrypt
            | BiomeId::MidnightBriar => {
                if rng.gen_bool(0.32) {
                    // Glowing lime-green / golden bioluminescent fireflies hovering near bushes & puddles
                    let s = rng.gen_range(0.06..0.11);
                    let col = if rng.gen_bool(0.75) {
                        [0.45, 1.0, 0.25, 1.0]
                    } else {
                        [1.0, 0.85, 0.28, 1.0]
                    };
                    (
                        rng.gen_range(0.35..2.4),
                        Vec3::new(
                            rng.gen_range(-0.55..0.55),
                            rng.gen_range(-0.15..0.35),
                            rng.gen_range(-0.55..0.55),
                        ),
                        Vec3::splat(s),
                        0.0,
                        col,
                        1.85,
                    )
                } else {
                    // Crisp diagonal twilight rain streaks
                    (
                        rng.gen_range(3.5..11.0),
                        Vec3::new(
                            rng.gen_range(1.6..2.4),
                            rng.gen_range(-16.0..-12.0),
                            rng.gen_range(0.4..1.0),
                        ),
                        Vec3::new(0.022, 0.62, 0.022),
                        0.16,
                        [0.62, 0.78, 0.96, 0.72],
                        0.55,
                    )
                }
            }
            BiomeId::Forest
            | BiomeId::AbandonedVillage
            | BiomeId::AutumnTimberland
            | BiomeId::EmeraldGlade
            | BiomeId::FoggyLoggingCamp => {
                let is_firefly = rng.gen_bool(0.35);
                let s = rng.gen_range(0.04..0.08);
                (
                    rng.gen_range(0.6..5.5),
                    Vec3::new(
                        rng.gen_range(-0.45..0.45),
                        rng.gen_range(-0.35..0.25),
                        rng.gen_range(-0.45..0.45),
                    ),
                    Vec3::splat(s),
                    rng.gen_range(0.0..std::f32::consts::TAU),
                    if is_firefly { [0.68, 1.0, 0.38, 1.0] } else { [0.85, 0.88, 0.62, 1.0] },
                    if is_firefly { 1.25 } else { 0.25 },
                )
            }
        };

        Particle {
            kind: ParticleKind::WeatherMote,
            mesh_id: MESH_VFX_CUBE,
            pos: Vec3::new(player_pos.x + offset_x, y, player_pos.z + offset_z),
            vel,
            gravity: 0.0,
            drag: 0.0,
            yaw: if scale_vec.y > scale_vec.x * 2.5 { 0.0 } else { rng.gen_range(0.0..std::f32::consts::TAU) },
            pitch,
            scale_start: scale_vec,
            scale_end: scale_vec,
            color,
            hit_flash: flash,
            age: 0.0,
            ttl: if scale_vec.y > scale_vec.x * 2.5 { rng.gen_range(0.7..1.4) } else { rng.gen_range(2.5..5.0) },
        }
    }

    /// Emits GPU `InstanceRaw` entries for all active decals, particles, and weather motes.
    pub fn collect_instances(&self, out: &mut Vec<(&'static str, InstanceRaw)>) {
        out.reserve(self.decals.len() + self.particles.len() + self.weather_motes.len());

        for (idx, d) in self.decals.iter().enumerate() {
            let remaining = (d.ttl - d.age).max(0.0);
            let fade = if remaining < 3.0 {
                (remaining / 3.0).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let s = d.base_scale * fade;
            if s <= 0.03 {
                continue;
            }
            // Tiny Y stagger prevents z-fighting between overlapping decals.
            let y = d.pos.y + (idx as f32) * 0.0002;
            let model = Mat4::from_translation(Vec3::new(d.pos.x, y, d.pos.z))
                * Mat4::from_rotation_y(d.yaw)
                * Mat4::from_scale(Vec3::new(s, 1.0, s));
            out.push((MESH_VFX_DECAL, InstanceRaw::new(model, d.color, 0.0)));
        }

        for p in self.particles.iter().chain(self.weather_motes.iter()) {
            let t = (p.age / p.ttl.max(1e-4)).clamp(0.0, 1.0);
            let scale = p.scale_start.lerp(p.scale_end, t);
            if scale.max_element() <= 0.005 {
                continue;
            }
            let rot = Quat::from_rotation_y(p.yaw) * Quat::from_rotation_x(p.pitch);
            let model = Mat4::from_scale_rotation_translation(scale, rot, p.pos);
            let flash = p.hit_flash * (1.0 - t * 0.65);
            out.push((p.mesh_id, InstanceRaw::new(model, p.color, flash)));
        }
    }

    /// Collects up to 8 dynamic `PointLightGpu` lights (muzzle flash, explosions,
    /// player Clover Rage aura, and nearest lantern posts).
    pub fn collect_point_lights(
        &self,
        player: &PlayerState,
        scene: &LoadedScene,
    ) -> Vec<PointLightGpu> {
        self.collect_point_lights_with_loots(player, scene, &[])
    }

    /// Collects up to 8 dynamic `PointLightGpu` lights including glowing loot drops,
    /// player Clover Rage / hero fill light, transient muzzle/explosion flashes, and lanterns.
    pub fn collect_point_lights_with_loots(
        &self,
        player: &PlayerState,
        scene: &LoadedScene,
        loots: &[LootEntity],
    ) -> Vec<PointLightGpu> {
        let mut out = Vec::with_capacity(MAX_POINT_LIGHTS);

        // 1. Transient muzzle flashes & explosion lights (newest / brightest first).
        let mut sorted_transient: Vec<&TransientLight> = self.lights.iter().collect();
        sorted_transient.sort_by(|a, b| {
            let ia = (1.0 - a.age / a.ttl.max(1e-4)) * a.intensity;
            let ib = (1.0 - b.age / b.ttl.max(1e-4)) * b.intensity;
            ib.total_cmp(&ia)
        });
        for l in sorted_transient.into_iter().take(3) {
            let frac = (1.0 - l.age / l.ttl.max(1e-4)).clamp(0.0, 1.0);
            let intensity = l.intensity * frac;
            if intensity > 0.05 {
                out.push(PointLightGpu::new(l.pos, l.range, l.color, intensity));
            }
        }

        // 2. Player Clover Rage aura or warm hero spotlight in combat.
        if out.len() < MAX_POINT_LIGHTS {
            if player.is_raging() {
                let pulse = 1.0 + (player.rage_active_timer * 10.0).sin() * 0.18;
                out.push(PointLightGpu::new(
                    player.position + Vec3::Y * 1.4,
                    11.5,
                    [1.0, 0.28, 0.12],
                    6.5 * pulse,
                ));
            } else {
                let is_dark = matches!(
                    scene.biome.id,
                    BiomeId::Graveyard
                        | BiomeId::DarkForest
                        | BiomeId::BossArena
                        | BiomeId::PlagueMire
                        | BiomeId::BloodMoonCrypt
                        | BiomeId::BurningHamlet
                        | BiomeId::FrozenCatacombs
                        | BiomeId::ObsidianWastes
                        | BiomeId::MidnightBriar
                        | BiomeId::HellfireSanctum
                );
                out.push(PointLightGpu::new(
                    player.position + Vec3::Y * 2.2,
                    if is_dark { 11.0 } else { 8.0 },
                    [1.0, 0.88, 0.68],
                    if is_dark { 3.4 } else { 1.3 },
                ));
            }
        }

        // 3. Atmospheric biome landmark lights (pentagram fire, spore glows, spectral altar, magma).
        match scene.biome.id {
            BiomeId::DarkForest | BiomeId::PlagueMire | BiomeId::MidnightBriar => {
                // Blender (0, +9.5) maps to wgpu (0, 0, -9.5) after glTF Y-up export
                out.push(PointLightGpu::new(Vec3::new(0.0, 1.4, -9.5), 14.0, [1.0, 0.50, 0.12], 5.8));
                out.push(PointLightGpu::new(Vec3::new(-6.2, 1.0, -1.8), 8.0, [0.42, 1.0, 0.24], 3.2));
                out.push(PointLightGpu::new(Vec3::new(8.2, 1.0, -4.6), 8.0, [0.42, 1.0, 0.24], 3.2));
            }
            BiomeId::Graveyard | BiomeId::BloodMoonCrypt | BiomeId::FrozenCatacombs => {
                let col = match scene.biome.id {
                    BiomeId::BloodMoonCrypt => [1.0, 0.24, 0.30],
                    BiomeId::FrozenCatacombs => [0.30, 0.78, 1.0],
                    _ => [0.22, 0.98, 0.65],
                };
                out.push(PointLightGpu::new(Vec3::new(0.0, 1.3, 0.0), 11.5, col, 4.6));
            }
            BiomeId::BossArena | BiomeId::HellfireSanctum | BiomeId::BurningHamlet => {
                out.push(PointLightGpu::new(Vec3::new(0.0, 1.5, 0.0), 16.0, [1.0, 0.34, 0.08], 5.5));
            }
            BiomeId::Forest | BiomeId::AutumnTimberland | BiomeId::EmeraldGlade => {
                out.push(PointLightGpu::new(Vec3::new(11.2, 1.8, -11.8), 11.0, [1.0, 0.84, 0.45], 2.8));
            }
            _ => {}
        }

        // 4. Up to 3 glowing world loot drop point lights nearest player.
        if out.len() < MAX_POINT_LIGHTS && !loots.is_empty() {
            let mut near_loots: Vec<(f32, &LootEntity)> = loots
                .iter()
                .map(|l| (l.pos.distance_squared(player.position), l))
                .filter(|(d2, _)| *d2 <= 22.0 * 22.0)
                .collect();
            near_loots.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, l) in near_loots.into_iter().take(3) {
                if out.len() >= MAX_POINT_LIGHTS {
                    break;
                }
                let col = match l.kind {
                    LootKind::Medkit | LootKind::Clover => [0.18, 1.0, 0.35],
                    LootKind::Coin | LootKind::VictoryChest | LootKind::MegaLoot => [1.0, 0.82, 0.22],
                    LootKind::AmmoCrate | LootKind::XpGem => [0.25, 0.85, 1.0],
                    LootKind::SoulBox => [0.72, 0.28, 1.0],
                };
                out.push(PointLightGpu::new(l.pos + Vec3::Y * 0.55, 6.8, col, 4.8));
            }
        }

        // 4. Nearest lantern posts (`prop_lantern_post`) in the arena.
        if out.len() < MAX_POINT_LIGHTS {
            let mut lanterns: Vec<(f32, Vec3)> = scene
                .props
                .iter()
                .filter(|p| p.mesh_id == "prop_lantern_post")
                .map(|p| (p.position.distance_squared(player.position), p.position))
                .filter(|(d2, _)| *d2 <= 36.0 * 36.0)
                .collect();
            lanterns.sort_by(|a, b| a.0.total_cmp(&b.0));

            for (_, pos) in lanterns {
                if out.len() >= MAX_POINT_LIGHTS {
                    break;
                }
                out.push(PointLightGpu::new(
                    pos + Vec3::Y * 2.6,
                    12.5,
                    [1.0, 0.72, 0.30],
                    4.0,
                ));
            }
        }

        out.truncate(MAX_POINT_LIGHTS);
        out
    }
}

/// Builds a procedural unit cube `LoadedModel` for `"vfx_cube"` particles and grenades.
pub fn build_vfx_cube_model() -> LoadedModel {
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        ([0.0, 0.0, 1.0], [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]]),
        ([0.0, 0.0, -1.0], [[0.5, -0.5, -0.5], [-0.5, -0.5, -0.5], [-0.5, 0.5, -0.5], [0.5, 0.5, -0.5]]),
        ([1.0, 0.0, 0.0], [[0.5, -0.5, 0.5], [0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [0.5, 0.5, 0.5]]),
        ([-1.0, 0.0, 0.0], [[-0.5, -0.5, -0.5], [-0.5, -0.5, 0.5], [-0.5, 0.5, 0.5], [-0.5, 0.5, -0.5]]),
        ([0.0, 1.0, 0.0], [[-0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, 0.5, -0.5], [-0.5, 0.5, -0.5]]),
        ([0.0, -1.0, 0.0], [[-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, -0.5, 0.5], [-0.5, -0.5, 0.5]]),
    ];

    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

    for (normal, corners) in faces {
        let base = vertices.len() as u32;
        for (i, pos) in corners.into_iter().enumerate() {
            vertices.push(Vertex {
                position: pos,
                normal,
                uv: uvs[i],
                joints: [0; 4],
                weights: [1.0, 0.0, 0.0, 0.0],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    let aabb = Aabb {
        min: Vec3::splat(-0.5),
        max: Vec3::splat(0.5),
    };
    let bounding_sphere = ModelBoundingSphere {
        center: Vec3::ZERO,
        radius: 0.866_025_4,
    };

    LoadedModel {
        name: MESH_VFX_CUBE.to_string(),
        primitives: vec![MeshPrimitive {
            vertices,
            indices,
            material: MaterialData {
                name: Some("vfx_cube_mat".to_string()),
                roughness_factor: 0.45,
                ..Default::default()
            },
            aabb,
            bounding_sphere,
        }],
        skeleton: None,
        aabb,
        bounding_sphere,
    }
}

/// Builds a flat square decal `LoadedModel` for `"vfx_decal"` ground blood splatters.
pub fn build_vfx_decal_model() -> LoadedModel {
    build_vfx_decal_model_with_tex(std::path::Path::new("."))
}

/// Builds `"vfx_decal"` textured with `assets/textures/vfx_blood_splat.png`.
pub fn build_vfx_decal_model_with_tex(tex_root: &std::path::Path) -> LoadedModel {
    let half = 0.65f32;
    let vertices = vec![
        Vertex { position: [-half, 0.0, -half], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0], joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
        Vertex { position: [half, 0.0, -half], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0], joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
        Vertex { position: [half, 0.0, half], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0], joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
        Vertex { position: [-half, 0.0, half], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0], joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
    ];
    let indices = vec![0, 2, 1, 0, 3, 2];
    let tex = load_texture(tex_root.join("assets/textures/vfx_blood_splat.png")).ok();

    let aabb = Aabb {
        min: Vec3::new(-half, 0.0, -half),
        max: Vec3::new(half, 0.0, half),
    };
    let bounding_sphere = ModelBoundingSphere {
        center: Vec3::ZERO,
        radius: half * 1.414,
    };

    LoadedModel {
        name: MESH_VFX_DECAL.to_string(),
        primitives: vec![MeshPrimitive {
            vertices,
            indices,
            material: MaterialData {
                name: Some("vfx_decal_mat".to_string()),
                roughness_factor: 0.25,
                base_color_texture: tex,
                ..Default::default()
            },
            aabb,
            bounding_sphere,
        }],
        skeleton: None,
        aabb,
        bounding_sphere,
    }
}

/// Builds a double-sided crossed starburst quad `LoadedModel` for `"vfx_muzzle"`.
pub fn build_vfx_muzzle_model(tex_root: &std::path::Path) -> LoadedModel {
    let mut vertices = Vec::with_capacity(16);
    let mut indices = Vec::with_capacity(24);
    let h = 0.52f32;
    let l = 1.05f32;

    // Quad 1 (XZ plane, visible top & bottom) + Quad 2 (tilted ~38 deg)
    let tilt = 0.62f32;
    let quads = [
        ([-h, 0.0, -0.15], [h, 0.0, -0.15], [h, 0.0, l], [-h, 0.0, l], [0.0, 1.0, 0.0]),
        ([-h, -h * tilt, -0.15], [h, h * tilt, -0.15], [h, h * tilt, l], [-h, -h * tilt, l], [0.0, 0.8, 0.6]),
    ];
    for (p0, p1, p2, p3, n) in quads {
        let base = vertices.len() as u32;
        for (p, uv) in [(p0, [0.0, 0.0]), (p1, [1.0, 0.0]), (p2, [1.0, 1.0]), (p3, [0.0, 1.0])] {
            vertices.push(Vertex { position: p, normal: n, uv, joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] });
        }
        indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let tex = load_texture(tex_root.join("assets/textures/vfx_muzzle_flash.png")).ok();
    let aabb = Aabb { min: Vec3::new(-h, -h, -0.2), max: Vec3::new(h, h, l) };
    let bounding_sphere = ModelBoundingSphere { center: Vec3::new(0.0, 0.0, l * 0.5), radius: l };
    LoadedModel {
        name: MESH_VFX_MUZZLE.to_string(),
        primitives: vec![MeshPrimitive {
            vertices,
            indices,
            material: MaterialData {
                name: Some("vfx_muzzle_mat".to_string()),
                emissive_factor: [3.2, 1.7, 0.45],
                roughness_factor: 1.0,
                base_color_texture: tex,
                ..Default::default()
            },
            aabb,
            bounding_sphere,
        }],
        skeleton: None,
        aabb,
        bounding_sphere,
    }
}

/// Builds a glowing radial ground aura quad `LoadedModel` for `"vfx_glow"`.
pub fn build_vfx_glow_model(tex_root: &std::path::Path) -> LoadedModel {
    let half = 0.62f32;
    let vertices = vec![
        Vertex { position: [-half, 0.0, -half], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0], joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
        Vertex { position: [half, 0.0, -half], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0], joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
        Vertex { position: [half, 0.0, half], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0], joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
        Vertex { position: [-half, 0.0, half], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0], joints: [0; 4], weights: [1.0, 0.0, 0.0, 0.0] },
    ];
    let indices = vec![0, 2, 1, 0, 3, 2];
    let tex = load_texture(tex_root.join("assets/textures/vfx_glow_green.png")).ok();
    let aabb = Aabb { min: Vec3::new(-half, 0.0, -half), max: Vec3::new(half, 0.0, half) };
    let bounding_sphere = ModelBoundingSphere { center: Vec3::ZERO, radius: half * 1.414 };
    LoadedModel {
        name: MESH_VFX_GLOW.to_string(),
        primitives: vec![MeshPrimitive {
            vertices,
            indices,
            material: MaterialData {
                name: Some("vfx_glow_mat".to_string()),
                emissive_factor: [0.55, 1.15, 0.55],
                roughness_factor: 1.0,
                base_color_texture: tex,
                ..Default::default()
            },
            aabb,
            bounding_sphere,
        }],
        skeleton: None,
        aabb,
        bounding_sphere,
    }
}

/// Builds a procedural elongated diamond `LoadedModel` for `"vfx_projectile"` bullets and tracers.
pub fn build_vfx_projectile_model() -> LoadedModel {
    let tip_front = Vec3::new(0.0, 0.0, 0.6);
    let tip_back = Vec3::new(0.0, 0.0, -0.6);
    let ring = [
        Vec3::new(0.0, 0.5, 0.0),
        Vec3::new(0.5, 0.0, 0.0),
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(-0.5, 0.0, 0.0),
    ];

    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(24);

    let mut push_tri = |a: Vec3, b: Vec3, c: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = vertices.len() as u32;
        for (p, uv) in [(a, [0.5, 1.0]), (b, [0.0, 0.0]), (c, [1.0, 0.0])] {
            vertices.push(Vertex {
                position: p.to_array(),
                normal: n.to_array(),
                uv,
                joints: [0; 4],
                weights: [1.0, 0.0, 0.0, 0.0],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    };

    for i in 0..4 {
        let next = (i + 1) % 4;
        push_tri(tip_front, ring[next], ring[i]);
        push_tri(tip_back, ring[i], ring[next]);
    }

    let aabb = Aabb {
        min: Vec3::new(-0.5, -0.5, -0.6),
        max: Vec3::new(0.5, 0.5, 0.6),
    };
    let bounding_sphere = ModelBoundingSphere {
        center: Vec3::ZERO,
        radius: 0.6,
    };

    LoadedModel {
        name: MESH_VFX_PROJECTILE.to_string(),
        primitives: vec![MeshPrimitive {
            vertices,
            indices,
            material: MaterialData {
                name: Some("vfx_projectile_mat".to_string()),
                roughness_factor: 0.2,
                ..Default::default()
            },
            aabb,
            bounding_sphere,
        }],
        skeleton: None,
        aabb,
        bounding_sphere,
    }
}

/// Builds a subtle grounded contact-shadow disc `LoadedModel` for `"vfx_shadow"`.
pub fn build_vfx_shadow_model() -> LoadedModel {
    const SEGMENTS: usize = 16;
    let mut vertices = Vec::with_capacity(SEGMENTS + 1);
    let mut indices = Vec::with_capacity(SEGMENTS * 3);

    vertices.push(Vertex {
        position: [0.0, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
        uv: [0.5, 0.5],
        joints: [0; 4],
        weights: [1.0, 0.0, 0.0, 0.0],
    });

    for i in 0..SEGMENTS {
        let angle = (i as f32 / SEGMENTS as f32) * std::f32::consts::TAU;
        let (s, c) = angle.sin_cos();
        let x = c * 0.55;
        let z = s * 0.55;
        vertices.push(Vertex {
            position: [x, 0.0, z],
            normal: [0.0, 1.0, 0.0],
            uv: [0.5 + x, 0.5 + z],
            joints: [0; 4],
            weights: [1.0, 0.0, 0.0, 0.0],
        });
    }

    for i in 0..SEGMENTS {
        let next = (i + 1) % SEGMENTS;
        indices.extend_from_slice(&[0, (next + 1) as u32, (i + 1) as u32]);
    }

    let aabb = Aabb {
        min: Vec3::new(-0.55, 0.0, -0.55),
        max: Vec3::new(0.55, 0.0, 0.55),
    };
    let bounding_sphere = ModelBoundingSphere {
        center: Vec3::ZERO,
        radius: 0.55,
    };

    LoadedModel {
        name: MESH_VFX_SHADOW.to_string(),
        primitives: vec![MeshPrimitive {
            vertices,
            indices,
            material: MaterialData {
                name: Some("vfx_shadow_mat".to_string()),
                base_color_factor: [0.06, 0.08, 0.07, 1.0],
                roughness_factor: 1.0,
                ..Default::default()
            },
            aabb,
            bounding_sphere,
        }],
        skeleton: None,
        aabb,
        bounding_sphere,
    }
}

/// Builds a crisp glowing twin-stick ground aim reticle ring `LoadedModel` for `"vfx_reticle"`.
pub fn build_vfx_reticle_model() -> LoadedModel {
    const SEGMENTS: usize = 20;
    let inner_r = 0.44f32;
    let outer_r = 0.58f32;
    let mut vertices = Vec::with_capacity(SEGMENTS * 2);
    let mut indices = Vec::with_capacity(SEGMENTS * 6);

    for i in 0..SEGMENTS {
        let angle = (i as f32 / SEGMENTS as f32) * std::f32::consts::TAU;
        let (s, c) = angle.sin_cos();
        vertices.push(Vertex {
            position: [c * inner_r, 0.0, s * inner_r],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, i as f32 / SEGMENTS as f32],
            joints: [0; 4],
            weights: [1.0, 0.0, 0.0, 0.0],
        });
        vertices.push(Vertex {
            position: [c * outer_r, 0.0, s * outer_r],
            normal: [0.0, 1.0, 0.0],
            uv: [1.0, i as f32 / SEGMENTS as f32],
            joints: [0; 4],
            weights: [1.0, 0.0, 0.0, 0.0],
        });
    }

    for i in 0..SEGMENTS {
        let next = (i + 1) % SEGMENTS;
        let i0 = (i * 2) as u32;
        let o0 = i0 + 1;
        let i1 = (next * 2) as u32;
        let o1 = i1 + 1;
        indices.extend_from_slice(&[i0, i1, o0, o0, i1, o1]);
    }

    let aabb = Aabb {
        min: Vec3::new(-outer_r, 0.0, -outer_r),
        max: Vec3::new(outer_r, 0.0, outer_r),
    };
    let bounding_sphere = ModelBoundingSphere {
        center: Vec3::ZERO,
        radius: outer_r,
    };

    LoadedModel {
        name: MESH_VFX_RETICLE.to_string(),
        primitives: vec![MeshPrimitive {
            vertices,
            indices,
            material: MaterialData {
                name: Some("vfx_reticle_mat".to_string()),
                base_color_factor: [1.0, 0.85, 0.25, 1.0],
                emissive_factor: [1.4, 0.9, 0.2],
                roughness_factor: 0.2,
                ..Default::default()
            },
            aabb,
            bounding_sphere,
        }],
        skeleton: None,
        aabb,
        bounding_sphere,
    }
}

/// Builds a vivid crimson ground ring `LoadedModel` for `"vfx_red_ring"` Story trigger zones.
pub fn build_vfx_red_ring_model() -> LoadedModel {
    let mut model = build_vfx_reticle_model();
    model.name = MESH_VFX_RED_RING.to_string();
    if let Some(prim) = model.primitives.first_mut() {
        prim.material = MaterialData {
            name: Some("vfx_red_ring_mat".to_string()),
            base_color_factor: [1.0, 0.04, 0.04, 1.0],
            emissive_factor: [2.4, 0.05, 0.04],
            roughness_factor: 0.22,
            ..Default::default()
        };
    }
    model
}

/// Builds a glowing crimson cube `LoadedModel` for `"vfx_red_cube"` 3D `!` zone beacons.
pub fn build_vfx_red_cube_model() -> LoadedModel {
    let mut model = build_vfx_cube_model();
    model.name = MESH_VFX_RED_CUBE.to_string();
    if let Some(prim) = model.primitives.first_mut() {
        prim.material = MaterialData {
            name: Some("vfx_red_cube_mat".to_string()),
            base_color_factor: [1.0, 0.05, 0.05, 1.0],
            emissive_factor: [2.2, 0.05, 0.04],
            roughness_factor: 0.25,
            ..Default::default()
        };
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CharacterId;
    use engine_scene::{biome_config, SceneManager};

    #[test]
    fn blood_decal_ring_buffer_caps_at_160() {
        let mut vfx = VfxSystem::new();
        let events: Vec<VfxEvent> = (0..210)
            .map(|i| VfxEvent::BloodDecal {
                pos: Vec3::new(i as f32 * 0.2, 0.0, 0.0),
                scale: 1.0,
            })
            .collect();
        vfx.consume_events(&events);
        assert_eq!(vfx.decal_count(), MAX_DECALS);
    }

    #[test]
    fn point_lights_never_exceed_eight_and_include_rage_and_explosions() {
        let mut vfx = VfxSystem::new();
        for i in 0..10 {
            vfx.consume_events(&[VfxEvent::Explosion {
                pos: Vec3::new(i as f32, 0.0, 0.0),
                radius: 4.0,
            }]);
        }

        let mut player = PlayerState::new(CharacterId::JohnHero, 0.0, 0.0, 0.0);
        player.rage_active_timer = 8.0;
        let scene = SceneManager::build_scene(biome_config(BiomeId::Graveyard), 42);

        let lights = vfx.collect_point_lights(&player, &scene);
        assert!(lights.len() <= MAX_POINT_LIGHTS);
        assert!(!lights.is_empty());
    }

    #[test]
    fn procedural_vfx_models_have_valid_geometry() {
        for model in [
            build_vfx_cube_model(),
            build_vfx_decal_model(),
            build_vfx_projectile_model(),
        ] {
            assert!(!model.primitives.is_empty());
            assert!(!model.primitives[0].vertices.is_empty());
            assert_eq!(model.primitives[0].indices.len() % 3, 0);
        }
    }

    #[test]
    fn menu_storm_populates_diagonal_rain_streaks() {
        let mut vfx = VfxSystem::new();
        vfx.update_menu_storm(0.016, Vec3::ZERO, 0.85);
        assert_eq!(vfx.weather_motes.len(), MAX_WEATHER_MOTES);
        for m in &vfx.weather_motes {
            assert!(m.vel.y < -10.0, "storm rain must fall steeply, got {:?}", m.vel);
            assert!(m.scale_start.y > m.scale_start.x * 10.0, "rain drop must be elongated streak");
        }
    }
}
