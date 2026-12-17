//! Pose blending and `AnimationPlayer` with smooth cross-fade transitions.

use crate::clip::{sample_clip, sanitize_chibi_pose};
use crate::skeleton::{rest_pose, LocalTransform};
use engine_assets::{AnimationClip, Skeleton};

/// Linearly blends translations/scales and slerps rotations from `pose_a` toward `pose_b`.
pub fn blend_poses(
    pose_a: &[LocalTransform],
    pose_b: &[LocalTransform],
    weight: f32,
) -> Vec<LocalTransform> {
    let len = pose_a.len().min(pose_b.len());
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        out.push(pose_a[i].lerp(pose_b[i], weight));
    }
    if pose_a.len() > len {
        out.extend_from_slice(&pose_a[len..]);
    } else if pose_b.len() > len {
        out.extend_from_slice(&pose_b[len..]);
    }
    out
}

/// Stateful animation playback controller supporting smooth cross-fade transitions.
#[derive(Debug, Clone)]
pub struct AnimationPlayer {
    pub current_clip: String,
    pub current_time: f32,
    pub speed: f32,
    pub looping: bool,
    previous_clip: Option<String>,
    previous_time: f32,
    previous_looping: bool,
    fade_duration: f32,
    fade_elapsed: f32,
}

impl Default for AnimationPlayer {
    fn default() -> Self {
        Self::new("idle")
    }
}

impl AnimationPlayer {
    pub fn new(initial_clip: impl Into<String>) -> Self {
        Self {
            current_clip: initial_clip.into(),
            current_time: 0.0,
            speed: 1.0,
            looping: true,
            previous_clip: None,
            previous_time: 0.0,
            previous_looping: true,
            fade_duration: 0.0,
            fade_elapsed: 0.0,
        }
    }

    /// Transitions smoothly to `clip` over `fade_duration` seconds.
    /// Calling `play` with the already-active clip leaves playback continuous.
    pub fn play(&mut self, clip: impl Into<String>, fade_duration: f32) {
        self.play_with_loop(clip, fade_duration, true);
    }

    /// Transitions smoothly to `clip` with explicit looping control.
    pub fn play_with_loop(&mut self, clip: impl Into<String>, fade_duration: f32, looping: bool) {
        let next_clip = clip.into();
        if self.current_clip == next_clip {
            self.looping = looping;
            return;
        }

        if fade_duration > 1e-4 {
            self.previous_clip = Some(std::mem::replace(&mut self.current_clip, next_clip));
            self.previous_time = self.current_time;
            self.previous_looping = self.looping;
            self.fade_duration = fade_duration;
            self.fade_elapsed = 0.0;
        } else {
            self.current_clip = next_clip;
            self.previous_clip = None;
            self.fade_duration = 0.0;
            self.fade_elapsed = 0.0;
        }

        self.current_time = 0.0;
        self.looping = looping;
    }

    /// Advances playback timers and active cross-fade progress by `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let scaled_dt = dt * self.speed;
        self.current_time += scaled_dt;

        if self.previous_clip.is_some() {
            self.previous_time += scaled_dt;
            self.fade_elapsed += dt;
            if self.fade_elapsed >= self.fade_duration {
                self.previous_clip = None;
                self.fade_duration = 0.0;
                self.fade_elapsed = 0.0;
            }
        }
    }

    /// Evaluates the current blended pose using `resolve_clip` to look up clips by name.
    pub fn evaluate<'a, F>(&self, skeleton: &Skeleton, resolve_clip: F) -> Vec<LocalTransform>
    where
        F: Fn(&str) -> Option<&'a AnimationClip>,
    {
        let current_pose = match resolve_clip(&self.current_clip) {
            Some(clip) => sample_clip(skeleton, clip, self.current_time, self.looping),
            None => rest_pose(skeleton),
        };

        if let Some(prev_name) = &self.previous_clip {
            if self.fade_duration > 1e-4 {
                let prev_pose = match resolve_clip(prev_name) {
                    Some(clip) => sample_clip(skeleton, clip, self.previous_time, self.previous_looping),
                    None => rest_pose(skeleton),
                };
                let weight = (self.fade_elapsed / self.fade_duration).clamp(0.0, 1.0);
                let mut blended = blend_poses(&prev_pose, &current_pose, weight);
                sanitize_chibi_pose(skeleton, &self.current_clip, &mut blended);
                return blended;
            }
        }

        current_pose
    }

    pub fn is_crossfading(&self) -> bool {
        self.previous_clip.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_assets::{AnimationChannel, Joint, KeyframeVec3};
    use glam::{Mat4, Quat, Vec3};
    use std::collections::HashMap;

    fn test_skeleton() -> Skeleton {
        let mut node_to_joint = HashMap::new();
        node_to_joint.insert(0, 0);
        Skeleton {
            joints: vec![Joint {
                node_index: 0,
                parent_index: None,
                name: "root".to_string(),
                rest_translation: Vec3::ZERO,
                rest_rotation: Quat::IDENTITY,
                rest_scale: Vec3::ONE,
                inverse_bind_matrix: Mat4::IDENTITY,
            }],
            node_to_joint,
        }
    }

    #[test]
    fn animation_player_crossfades_smoothly() {
        let skel = test_skeleton();
        let idle = AnimationClip {
            name: "idle".to_string(),
            duration: 1.0,
            channels: vec![AnimationChannel {
                joint_index: 0,
                translations: vec![KeyframeVec3 {
                    time: 0.0,
                    value: Vec3::new(0.0, 0.0, 0.0),
                }],
                ..Default::default()
            }],
        };
        let run = AnimationClip {
            name: "run".to_string(),
            duration: 1.0,
            channels: vec![AnimationChannel {
                joint_index: 0,
                translations: vec![KeyframeVec3 {
                    time: 0.0,
                    value: Vec3::new(10.0, 0.0, 0.0),
                }],
                ..Default::default()
            }],
        };

        let mut player = AnimationPlayer::new("idle");
        player.play("run", 0.4);
        assert!(player.is_crossfading());

        player.update(0.2);
        let pose = player.evaluate(&skel, |name| match name {
            "idle" => Some(&idle),
            "run" => Some(&run),
            _ => None,
        });
        assert!((pose[0].translation.x - 5.0).abs() < 1e-4);

        player.update(0.25);
        assert!(!player.is_crossfading());
        let final_pose = player.evaluate(&skel, |name| match name {
            "idle" => Some(&idle),
            "run" => Some(&run),
            _ => None,
        });
        assert!((final_pose[0].translation.x - 10.0).abs() < 1e-4);
    }
}
