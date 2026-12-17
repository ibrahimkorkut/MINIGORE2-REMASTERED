//! Scene graph types, 7 `BiomeId` environments, frustum culling, and LOD helpers.

use glam::{Mat4, Vec2, Vec3, Vec4};
use serde::{Deserialize, Serialize};

/// All 20 playable arena biomes in Minigore 2: Zombies Remastered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BiomeId {
    Forest,
    Graveyard,
    SnowyWilderness,
    Desert,
    AbandonedVillage,
    DarkForest,
    BossArena,
    AutumnTimberland,
    PlagueMire,
    FrostbiteSummit,
    BloodMoonCrypt,
    RedCanyonOutpost,
    BurningHamlet,
    EmeraldGlade,
    FrozenCatacombs,
    ObsidianWastes,
    FoggyLoggingCamp,
    MidnightBriar,
    GlacialBastion,
    HellfireSanctum,
}

impl BiomeId {
    /// Returns all 20 biomes in campaign progression order.
    pub const fn all() -> [BiomeId; 20] {
        [
            BiomeId::Forest,
            BiomeId::Graveyard,
            BiomeId::SnowyWilderness,
            BiomeId::Desert,
            BiomeId::AbandonedVillage,
            BiomeId::DarkForest,
            BiomeId::BossArena,
            BiomeId::AutumnTimberland,
            BiomeId::PlagueMire,
            BiomeId::FrostbiteSummit,
            BiomeId::BloodMoonCrypt,
            BiomeId::RedCanyonOutpost,
            BiomeId::BurningHamlet,
            BiomeId::EmeraldGlade,
            BiomeId::FrozenCatacombs,
            BiomeId::ObsidianWastes,
            BiomeId::FoggyLoggingCamp,
            BiomeId::MidnightBriar,
            BiomeId::GlacialBastion,
            BiomeId::HellfireSanctum,
        ]
    }

    pub const fn id_str(self) -> &'static str {
        match self {
            BiomeId::Forest => "forest",
            BiomeId::Graveyard => "graveyard",
            BiomeId::SnowyWilderness => "snowy_wilderness",
            BiomeId::Desert => "desert",
            BiomeId::AbandonedVillage => "abandoned_village",
            BiomeId::DarkForest => "dark_forest",
            BiomeId::BossArena => "boss_arena",
            BiomeId::AutumnTimberland => "autumn_timberland",
            BiomeId::PlagueMire => "plague_mire",
            BiomeId::FrostbiteSummit => "frostbite_summit",
            BiomeId::BloodMoonCrypt => "blood_moon_crypt",
            BiomeId::RedCanyonOutpost => "red_canyon_outpost",
            BiomeId::BurningHamlet => "burning_hamlet",
            BiomeId::EmeraldGlade => "emerald_glade",
            BiomeId::FrozenCatacombs => "frozen_catacombs",
            BiomeId::ObsidianWastes => "obsidian_wastes",
            BiomeId::FoggyLoggingCamp => "foggy_logging_camp",
            BiomeId::MidnightBriar => "midnight_briar",
            BiomeId::GlacialBastion => "glacial_bastion",
            BiomeId::HellfireSanctum => "hellfire_sanctum",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            BiomeId::Forest => "Whispering Forest",
            BiomeId::Graveyard => "Cursed Graveyard",
            BiomeId::SnowyWilderness => "Snowy Wilderness",
            BiomeId::Desert => "Scorched Desert",
            BiomeId::AbandonedVillage => "Abandoned Village",
            BiomeId::DarkForest => "Dark Forest",
            BiomeId::BossArena => "Cossack Boss Arena",
            BiomeId::AutumnTimberland => "Autumn Timberland",
            BiomeId::PlagueMire => "Plague Mire",
            BiomeId::FrostbiteSummit => "Frostbite Summit",
            BiomeId::BloodMoonCrypt => "Blood Moon Crypt",
            BiomeId::RedCanyonOutpost => "Red Canyon Outpost",
            BiomeId::BurningHamlet => "Burning Hamlet",
            BiomeId::EmeraldGlade => "Emerald Glade",
            BiomeId::FrozenCatacombs => "Frozen Catacombs",
            BiomeId::ObsidianWastes => "Obsidian Wastes",
            BiomeId::FoggyLoggingCamp => "Foggy Logging Camp",
            BiomeId::MidnightBriar => "Midnight Briar",
            BiomeId::GlacialBastion => "Glacial Bastion",
            BiomeId::HellfireSanctum => "Hellfire Sanctum",
        }
    }

    pub fn from_id_str(s: &str) -> Option<BiomeId> {
        match s {
            "snow" => Some(BiomeId::SnowyWilderness),
            "village" => Some(BiomeId::AbandonedVillage),
            "boss" => Some(BiomeId::BossArena),
            other => Self::all().into_iter().find(|b| b.id_str() == other),
        }
    }
}

/// Post-process color grading parameters per biome.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ColorGrading {
    pub tint: [f32; 3],
    pub contrast: f32,
    pub saturation: f32,
}

impl Default for ColorGrading {
    fn default() -> Self {
        Self {
            tint: [1.0, 1.0, 1.0],
            contrast: 1.05,
            saturation: 1.0,
        }
    }
}

/// Procedural prop scatter rule defining count, scale range, and collision footprint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropScatterRule {
    pub mesh_id: String,
    pub count: usize,
    pub min_scale: f32,
    pub max_scale: f32,
    pub min_dist_from_center: f32,
    pub collider_radius: Option<f32>,
}

/// Placed prop instance inside a generated arena scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropPlacement {
    pub mesh_id: String,
    pub position: Vec3,
    pub rotation_y: f32,
    pub scale: Vec3,
    pub collider_radius: Option<f32>,
}

/// Full visual, lighting, arena boundary, and mission configuration for a biome.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BiomeConfig {
    pub id: BiomeId,
    pub name: String,
    pub sky_color: [f32; 3],
    pub fog_color: [f32; 3],
    pub fog_density: f32,
    pub sun_direction: Vec3,
    pub sun_color: [f32; 3],
    pub sun_intensity: f32,
    pub ambient_color: [f32; 3],
    pub color_grading: ColorGrading,
    pub arena_half_extents: Vec2,
    pub arena_radius: f32,
    pub ground_mesh_id: String,
    pub prop_scatter: Vec<PropScatterRule>,
    pub spawn_portal_positions: Vec<Vec3>,
    pub mission_target_kills: u32,
    pub mission_waves: u32,
}

/// Six normalized view-frustum planes `(nx, ny, nz, d)` pointing inward.
#[derive(Debug, Clone, Copy)]
pub struct FrustumPlanes {
    pub planes: [Vec4; 6],
}

impl FrustumPlanes {
    /// Extracts normalized Gribb-Hartmann frustum planes from a column-major `view_proj` matrix.
    pub fn from_view_proj(view_proj: Mat4) -> Self {
        let m = view_proj.transpose();
        let row0 = m.x_axis;
        let row1 = m.y_axis;
        let row2 = m.z_axis;
        let row3 = m.w_axis;

        let raw = [
            row3 + row0, // Left
            row3 - row0, // Right
            row3 + row1, // Bottom
            row3 - row1, // Top
            row2,        // Near (wgpu [0, 1] depth)
            row3 - row2, // Far
        ];

        let mut planes = [Vec4::ZERO; 6];
        for (i, p) in raw.into_iter().enumerate() {
            let n_len = Vec3::new(p.x, p.y, p.z).length();
            planes[i] = if n_len > 1e-6 { p / n_len } else { p };
        }
        Self { planes }
    }
}

/// Returns `true` if a world-space sphere intersects or lies inside `frustum`.
pub fn is_sphere_visible(frustum: &FrustumPlanes, center: Vec3, radius: f32) -> bool {
    for plane in &frustum.planes {
        let dist = plane.x * center.x + plane.y * center.y + plane.z * center.z + plane.w;
        if dist < -radius {
            return false;
        }
    }
    true
}

/// Returns LOD index (`0` for close detail, `1` for distant simplified mesh).
pub fn select_lod(distance: f32, lod1_distance: f32) -> u8 {
    if distance >= lod1_distance {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frustum_culling_accepts_center_and_rejects_behind_camera() {
        let view = Mat4::look_at_rh(
            Vec3::new(0.0, 15.0, 15.0),
            Vec3::ZERO,
            Vec3::Y,
        );
        let proj = Mat4::perspective_rh(45f32.to_radians(), 16.0 / 9.0, 0.1, 100.0);
        let frustum = FrustumPlanes::from_view_proj(proj * view);

        assert!(is_sphere_visible(&frustum, Vec3::ZERO, 1.0));
        assert!(!is_sphere_visible(&frustum, Vec3::new(0.0, 25.0, 40.0), 1.0));
        assert_eq!(select_lod(10.0, 28.0), 0);
        assert_eq!(select_lod(32.0, 28.0), 1);
    }
}
