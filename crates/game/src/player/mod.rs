//! Player entity state, twin-stick movement/aiming, dash i-frames, and Clover Beast/Rage mode.

use crate::types::{AudioTrigger, CharacterId};
use engine_physics::PhysicsWorld;
use glam::{Vec2, Vec3};

pub const RAGE_DURATION_SECS: f32 = 10.0;
pub const RAGE_SCALE_MULT: f32 = 1.35;
pub const RAGE_SPEED_MULT: f32 = 1.40;
pub const RAGE_DAMAGE_MULT: f32 = 2.20;
pub const RAGE_FIRE_RATE_MULT: f32 = 1.60;

pub const DASH_DURATION_SECS: f32 = 0.18;
pub const DASH_COOLDOWN_SECS: f32 = 1.40;
pub const DASH_SPEED: f32 = 21.0;

pub const DOWNED_BLEEDOUT_SECS: f32 = 20.0;
pub const REVIVE_DURATION_SECS: f32 = 2.5;
pub const REVIVE_RADIUS: f32 = 2.4;
pub const DEATH_FALL_DURATION_SECS: f32 = 0.75;

/// Events emitted by `PlayerState::update` for the simulation to forward.
#[derive(Debug, Default, Clone)]
pub struct PlayerStepEvents {
    pub triggered_rage: bool,
    pub dashed: bool,
    pub audio: Vec<AudioTrigger>,
}

/// Complete runtime state of the local hero character.
#[derive(Debug, Clone)]
pub struct PlayerState {
    pub character: CharacterId,
    pub position: Vec3,
    pub yaw: f32,
    pub velocity: Vec3,
    pub hp: f32,
    pub max_hp: f32,
    pub armor: f32,
    pub max_armor: f32,
    pub speed: f32,
    pub radius: f32,
    pub half_height: f32,
    pub dash_cooldown: f32,
    pub dash_timer: f32,
    pub dash_dir: Vec3,
    pub invuln_timer: f32,
    pub hit_flash: f32,
    pub clovers: u8,
    pub rage_active_timer: f32,
    pub ability_cooldown: f32,
    pub ability_active_timer: f32,
    pub dual_wield_timer: f32,
    pub beast_claw_cooldown: f32,
    pub beast_claw_combo_side: u8,
    pub downed: bool,
    pub downed_timer: f32,
    pub revive_progress: f32,
    pub death_elapsed: f32,
    pub anim_clip: &'static str,
    pub anim_time: f32,
}

impl PlayerState {
    pub fn new(
        character: CharacterId,
        bonus_max_hp: f32,
        bonus_speed: f32,
        max_armor: f32,
    ) -> Self {
        let max_hp = character.base_hp() + bonus_max_hp;
        let total_armor = max_armor + character.base_armor();
        Self {
            character,
            position: Vec3::new(0.0, 0.0, 0.0),
            yaw: 0.0,
            velocity: Vec3::ZERO,
            hp: max_hp,
            max_hp,
            armor: total_armor,
            max_armor: total_armor,
            speed: character.base_speed() + bonus_speed,
            radius: 0.45,
            half_height: 0.55,
            dash_cooldown: 0.0,
            dash_timer: 0.0,
            dash_dir: Vec3::Z,
            invuln_timer: 0.0,
            hit_flash: 0.0,
            clovers: 0,
            rage_active_timer: 0.0,
            ability_cooldown: 0.0,
            ability_active_timer: 0.0,
            dual_wield_timer: 0.0,
            beast_claw_cooldown: 0.0,
            beast_claw_combo_side: 0,
            downed: false,
            downed_timer: 0.0,
            revive_progress: 0.0,
            death_elapsed: 0.0,
            anim_clip: "Idle",
            anim_time: 0.0,
        }
    }

    #[inline]
    pub fn is_downed(&self) -> bool {
        self.downed && self.hp > 0.0
    }

    #[inline]
    pub fn is_standing(&self) -> bool {
        self.is_alive() && !self.downed
    }

    #[inline]
    pub fn is_alive(&self) -> bool {
        self.hp > 0.0
    }

    #[inline]
    pub fn is_dead(&self) -> bool {
        !self.is_alive()
    }

    /// Returns eased collapse progress in `[0.0, 1.0]` while dead on the ground.
    #[inline]
    pub fn death_fall_progress(&self) -> f32 {
        if self.is_alive() {
            return 0.0;
        }
        let t = (self.death_elapsed / DEATH_FALL_DURATION_SECS).clamp(0.0, 1.0);
        1.0 - (1.0 - t).powi(3)
    }

    /// Advances corpse collapse and death animation timers after fatal damage.
    pub fn tick_dead(&mut self, dt: f32) {
        if self.is_alive() {
            return;
        }
        let dt = dt.max(0.0);
        self.death_elapsed += dt;
        self.anim_time += dt;
        self.hit_flash = (self.hit_flash - dt * 1.5).max(0.0);
        self.velocity = Vec3::ZERO;
        self.anim_clip = "Death";
    }

    #[inline]
    pub fn is_raging(&self) -> bool {
        self.rage_active_timer > 0.0
    }

    #[inline]
    pub fn is_dashing(&self) -> bool {
        self.dash_timer > 0.0
    }

    #[inline]
    pub fn is_invulnerable(&self) -> bool {
        self.invuln_timer > 0.0 || self.dash_timer > 0.0
    }

    #[inline]
    pub fn model_scale(&self) -> f32 {
        if self.is_raging() {
            RAGE_SCALE_MULT
        } else {
            1.0
        }
    }

    #[inline]
    pub fn effective_speed(&self) -> f32 {
        if self.is_raging() {
            self.speed * RAGE_SPEED_MULT
        } else {
            self.speed
        }
    }

    #[inline]
    pub fn damage_multiplier(&self) -> f32 {
        let active_dmg = if self.ability_active_timer > 0.0 {
            match self.character {
                CharacterId::JohnHero => 1.25,
                CharacterId::EvanHsu => 1.35,
                CharacterId::WhiteGangsterGore => 1.20,
                _ => 1.0,
            }
        } else {
            1.0
        };
        self.character.damage_mult()
            * active_dmg
            * if self.is_raging() {
                RAGE_DAMAGE_MULT
            } else {
                1.0
            }
    }

    #[inline]
    pub fn fire_rate_multiplier(&self) -> f32 {
        let active_rate = if self.ability_active_timer > 0.0 {
            match self.character {
                CharacterId::JohnHero => 1.45,
                CharacterId::GangsterGore => 1.85,
                CharacterId::WhiteGangsterGore => 1.75,
                CharacterId::EvanHsu => 1.55,
                _ => 1.0,
            }
        } else {
            1.0
        };
        active_rate
            * if self.is_raging() {
                RAGE_FIRE_RATE_MULT
            } else {
                1.0
            }
    }

    #[inline]
    pub fn has_infinite_ammo_buff(&self) -> bool {
        matches!(
            self.character,
            CharacterId::GangsterGore | CharacterId::WhiteGangsterGore
        ) && self.ability_active_timer > 0.0
    }

    #[inline]
    pub fn aim_direction(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos()).normalize_or_zero()
    }

    /// Adds 1 clover (up to 3). Automatically activates 10s Clover Rage when reaching 3 clovers.
    /// Returns `true` if Rage activated.
    pub fn collect_clover(&mut self) -> bool {
        self.clovers = (self.clovers + 1).min(3);
        if self.clovers >= 3 {
            self.activate_rage()
        } else {
            false
        }
    }

    /// Manually activates Clover Rage when holding 3 clovers (e.g., Space/Q pressed).
    pub fn try_activate_rage(&mut self) -> bool {
        if self.clovers >= 3 && !self.is_raging() {
            self.activate_rage()
        } else {
            false
        }
    }

    fn activate_rage(&mut self) -> bool {
        self.clovers = 0;
        self.rage_active_timer = RAGE_DURATION_SECS;
        self.beast_claw_cooldown = 0.0;
        self.beast_claw_combo_side = 0;
        self.invuln_timer = self.invuln_timer.max(0.75);
        self.anim_clip = "Special";
        self.anim_time = 0.0;
        true
    }

    pub fn extend_rage_duration(&mut self, extra_secs: f32) {
        if self.is_raging() && extra_secs > 0.0 {
            self.rage_active_timer += extra_secs;
        }
    }

    /// Applies incoming damage (armor absorbs first). Returns actual HP lost.
    pub fn take_damage(&mut self, amount: f32) -> f32 {
        self.take_damage_with_coop(amount, false)
    }

    /// Applies incoming damage; in co-op when a standing teammate exists, fatal damage puts the player into `downed` state.
    pub fn take_damage_with_coop(&mut self, amount: f32, has_standing_teammate: bool) -> f32 {
        if !self.is_standing() || amount <= 0.0 || self.is_invulnerable() {
            return 0.0;
        }

        let mut remaining = amount * (1.0 - self.character.damage_reduction());
        if self.armor > 0.0 {
            let absorbed = remaining.min(self.armor);
            self.armor -= absorbed;
            remaining -= absorbed;
        }

        let prev_hp = self.hp;
        let next_hp = self.hp - remaining;
        if next_hp <= 0.0 && has_standing_teammate {
            self.downed = true;
            self.hp = 1.0;
            self.downed_timer = DOWNED_BLEEDOUT_SECS;
            self.revive_progress = 0.0;
            self.invuln_timer = 1.0;
            self.hit_flash = 0.35;
            self.anim_clip = "Death";
            self.anim_time = 0.0;
            return prev_hp;
        }

        self.hp = next_hp.max(0.0);
        self.invuln_timer = 0.45;
        self.hit_flash = 0.25;
        if !self.is_alive() {
            self.downed = false;
            self.downed_timer = 0.0;
            self.revive_progress = 0.0;
            self.rage_active_timer = 0.0;
            self.ability_active_timer = 0.0;
            self.dual_wield_timer = 0.0;
            self.death_elapsed = 0.0;
            self.anim_clip = "Death";
            self.anim_time = 0.0;
        } else {
            self.anim_clip = "Hit";
            self.anim_time = 0.0;
        }
        prev_hp - self.hp
    }

    /// Ticks bleedout timer when downed; returns `true` if the player bled out completely.
    pub fn tick_downed(&mut self, dt: f32) -> bool {
        if !self.is_downed() {
            return false;
        }
        self.anim_time += dt;
        self.hit_flash = (self.hit_flash - dt).max(0.0);
        self.velocity = Vec3::ZERO;
        self.anim_clip = "Death";
        self.downed_timer = (self.downed_timer - dt).max(0.0);
        if self.downed_timer <= 0.0 {
            self.downed = false;
            self.hp = 0.0;
            self.revive_progress = 0.0;
            self.rage_active_timer = 0.0;
            self.ability_active_timer = 0.0;
            self.dual_wield_timer = 0.0;
            self.death_elapsed = 0.0;
            self.anim_clip = "Death";
            self.anim_time = 0.0;
            true
        } else {
            false
        }
    }

    /// Revives a downed teammate back to 50% HP with brief spawn invulnerability.
    pub fn revive(&mut self) {
        self.downed = false;
        self.downed_timer = 0.0;
        self.revive_progress = 0.0;
        self.death_elapsed = 0.0;
        self.hp = (self.max_hp * 0.5).max(1.0);
        self.invuln_timer = 1.5;
        self.anim_clip = "Idle";
        self.anim_time = 0.0;
    }

    pub fn heal(&mut self, amount: f32) {
        if self.is_standing() && amount > 0.0 {
            self.hp = (self.hp + amount).min(self.max_hp);
        }
    }

    /// Updates aim yaw directly from a twin-stick world target point.
    pub fn aim_at_world(&mut self, aim_world: Vec3) {
        let dx = aim_world.x - self.position.x;
        let dz = aim_world.z - self.position.z;
        if dx * dx + dz * dz > 1e-4 {
            self.yaw = dx.atan2(dz);
        }
    }

    /// Updates aim yaw from a 2D gamepad right-stick axis `(x, y)`.
    pub fn aim_with_stick(&mut self, stick: Vec2) {
        if stick.length_squared() > 0.04 {
            self.yaw = stick.x.atan2(stick.y);
        }
    }

    /// Advances player movement, dash, timers, and animation state using `PhysicsWorld::move_and_slide`.
    pub fn update(
        &mut self,
        dt: f32,
        move_axis: Vec2,
        aim_world: Vec3,
        is_firing: bool,
        is_reloading: bool,
        dash_pressed: bool,
        rage_pressed: bool,
        physics: &PhysicsWorld,
    ) -> PlayerStepEvents {
        let mut events = PlayerStepEvents::default();

        if !self.is_standing() {
            if self.is_dead() {
                self.tick_dead(dt);
            } else {
                self.anim_time += dt;
                self.velocity = Vec3::ZERO;
                self.anim_clip = "Death";
            }
            return events;
        }

        self.anim_time += dt;

        self.dash_cooldown = (self.dash_cooldown - dt).max(0.0);
        self.dash_timer = (self.dash_timer - dt).max(0.0);
        self.invuln_timer = (self.invuln_timer - dt).max(0.0);
        self.hit_flash = (self.hit_flash - dt).max(0.0);
        self.rage_active_timer = (self.rage_active_timer - dt).max(0.0);
        self.ability_cooldown = (self.ability_cooldown - dt).max(0.0);
        self.ability_active_timer = (self.ability_active_timer - dt).max(0.0);
        self.dual_wield_timer = (self.dual_wield_timer - dt).max(0.0);
        self.beast_claw_cooldown = (self.beast_claw_cooldown - dt).max(0.0);

        let armor_regen = self.character.armor_regen_per_sec();
        if armor_regen > 0.0 && self.max_armor > 0.0 && self.armor < self.max_armor {
            self.armor = (self.armor + armor_regen * dt).min(self.max_armor);
        }

        self.aim_at_world(aim_world);

        if rage_pressed && self.try_activate_rage() {
            events.triggered_rage = true;
            events.audio.push(AudioTrigger::RageActivate);
        }

        let move_dir = if move_axis.length_squared() > 1e-4 {
            let n = move_axis.normalize();
            Vec3::new(n.x, 0.0, n.y)
        } else {
            Vec3::ZERO
        };

        if dash_pressed && self.dash_cooldown <= 0.0 && self.dash_timer <= 0.0 {
            let dir = if move_dir.length_squared() > 1e-4 {
                move_dir
            } else {
                self.aim_direction()
            };
            self.dash_dir = dir.normalize_or_zero();
            self.dash_timer = DASH_DURATION_SECS;
            self.dash_cooldown = DASH_COOLDOWN_SECS * self.character.dash_cooldown_mult();
            self.invuln_timer = self.invuln_timer.max(DASH_DURATION_SECS + 0.08);
            events.dashed = true;
        }

        let desired_vel = if self.dash_timer > 0.0 {
            self.dash_dir * DASH_SPEED
        } else {
            move_dir * self.effective_speed()
        };

        self.velocity = desired_vel;
        let desired_delta = desired_vel * dt;

        // Capsule center sits at y = half_height + radius so feet rest on y = 0.0.
        let capsule_y = self.half_height + self.radius;
        let start_capsule = Vec3::new(self.position.x, capsule_y, self.position.z);
        let moved = physics.move_and_slide(
            start_capsule,
            Vec3::new(desired_delta.x, 0.0, desired_delta.z),
            self.radius,
            self.half_height,
            None,
        );
        self.position = Vec3::new(moved.x, 0.0, moved.z);

        // Select animation clip.
        let speed_sq = Vec2::new(self.velocity.x, self.velocity.z).length_squared();
        self.anim_clip = if self.hit_flash > 0.12 {
            "Hit"
        } else if self.dash_timer > 0.0 || self.rage_active_timer > RAGE_DURATION_SECS - 0.55 {
            "Special"
        } else if is_reloading {
            "Reload"
        } else if is_firing {
            "Shoot"
        } else if speed_sq > 0.25 {
            if self.is_raging() || speed_sq > (self.speed * 0.85).powi(2) {
                "Run"
            } else {
                "Walk"
            }
        } else {
            "Idle"
        };

        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_moves_and_slides_against_arena_bounds() {
        let mut physics = PhysicsWorld::default();
        physics.add_arena_bounds(Vec2::new(10.0, 10.0), 4.0, 1.0, 1);

        let mut player = PlayerState::new(CharacterId::JohnHero, 0.0, 0.0, 0.0);
        player.position = Vec3::new(9.0, 0.0, 0.0);

        for _ in 0..20 {
            player.update(
                0.05,
                Vec2::new(1.0, 0.5),
                Vec3::new(12.0, 0.0, 3.0),
                false,
                false,
                false,
                false,
                &physics,
            );
        }

        assert!(player.position.x < 9.7, "should stop at +X wall: {}", player.position.x);
        assert!(player.position.z > 2.0, "should slide along +Z: {}", player.position.z);
    }

    #[test]
    fn dash_grants_brief_iframes_and_cooldown() {
        let physics = PhysicsWorld::default();
        let mut player = PlayerState::new(CharacterId::JennyHunter, 0.0, 0.0, 0.0);

        let ev = player.update(
            0.016,
            Vec2::new(0.0, 1.0),
            Vec3::new(0.0, 0.0, 5.0),
            false,
            false,
            true,
            false,
            &physics,
        );
        assert!(ev.dashed);
        assert!(player.is_dashing());
        assert!(player.is_invulnerable());
        assert_eq!(player.take_damage(50.0), 0.0, "i-frames must block damage during dash");
        assert!(player.position.z > 0.2);
    }

    #[test]
    fn three_clovers_activate_ten_second_beast_rage_mode() {
        let mut player = PlayerState::new(CharacterId::JohnHero, 0.0, 0.0, 0.0);
        let base_speed = player.effective_speed();
        let base_dmg = player.damage_multiplier();

        assert!(!player.collect_clover());
        assert_eq!(player.clovers, 1);
        assert!(!player.collect_clover());
        assert_eq!(player.clovers, 2);
        assert!(player.collect_clover());

        assert!(player.is_raging());
        assert!((player.rage_active_timer - 10.0).abs() < 1e-4);
        assert!((player.model_scale() - 1.35).abs() < 1e-4);
        assert!((player.effective_speed() - base_speed * 1.4).abs() < 1e-3);
        assert!((player.damage_multiplier() - base_dmg * 2.2).abs() < 1e-3);
    }

    #[test]
    fn rage_key_activates_when_holding_three_clovers() {
        let physics = PhysicsWorld::default();
        let mut player = PlayerState::new(CharacterId::RangerWarden, 0.0, 0.0, 30.0);
        player.clovers = 3;

        let ev = player.update(
            0.016,
            Vec2::ZERO,
            Vec3::Z,
            false,
            false,
            false,
            true,
            &physics,
        );
        assert!(ev.triggered_rage);
        assert!(player.is_raging());
        assert!(ev.audio.contains(&AudioTrigger::RageActivate));
    }

    #[test]
    fn fatal_damage_sets_dead_state_and_ticks_fall_progress() {
        let mut player = PlayerState::new(CharacterId::JohnHero, 0.0, 0.0, 0.0);
        player.clovers = 3;
        assert!(player.try_activate_rage());
        assert!(player.is_raging());
        player.invuln_timer = 0.0;

        player.take_damage(9999.0);
        assert!(player.is_dead());
        assert!(!player.is_alive());
        assert!(!player.is_downed());
        assert!(!player.is_raging());
        assert_eq!(player.anim_clip, "Death");
        assert_eq!(player.death_fall_progress(), 0.0);

        player.tick_dead(DEATH_FALL_DURATION_SECS * 0.5);
        let mid = player.death_fall_progress();
        assert!(mid > 0.5 && mid < 1.0, "expected eased progress in (0.5, 1.0), got {mid}");

        player.tick_dead(DEATH_FALL_DURATION_SECS);
        assert!((player.death_fall_progress() - 1.0).abs() < 1e-5);
        assert_eq!(player.velocity, Vec3::ZERO);
    }
}
