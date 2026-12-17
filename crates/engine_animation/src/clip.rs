//! Animation clip sampling using binary-search keyframe interpolation.

use crate::skeleton::{rest_pose, LocalTransform};
use engine_assets::{AnimationClip, KeyframeQuat, KeyframeVec3, Skeleton};
use glam::{Quat, Vec3};

/// Samples `clip` at `time` seconds, producing one `LocalTransform` per joint in `skeleton`.
pub fn sample_clip(
    skeleton: &Skeleton,
    clip: &AnimationClip,
    time: f32,
    looping: bool,
) -> Vec<LocalTransform> {
    let mut pose = rest_pose(skeleton);
    if pose.is_empty() {
        return pose;
    }

    let t = normalize_sample_time(time, clip.duration, looping);

    for channel in &clip.channels {
        let Some(joint_tf) = pose.get_mut(channel.joint_index) else {
            continue;
        };
        if !channel.translations.is_empty() {
            joint_tf.translation = sample_vec3_track(&channel.translations, t);
        }
        if !channel.rotations.is_empty() {
            joint_tf.rotation = sample_quat_track(&channel.rotations, t);
        }
        if !channel.scales.is_empty() {
            joint_tf.scale = sample_vec3_track(&channel.scales, t);
        }
    }

    sanitize_chibi_pose(skeleton, &clip.name, &mut pose);
    pose
}

fn chibi_bone_max_angle_rad(bone_name: &str, is_death: bool) -> Option<f32> {
    match bone_name.to_ascii_lowercase().as_str() {
        "head" => Some(13.0_f32.to_radians()),
        "spine" | "chest" => Some(11.0_f32.to_radians()),
        "pelvis" | "root" => Some(if is_death {
            50.0_f32.to_radians()
        } else {
            12.0_f32.to_radians()
        }),
        "arm_l" | "arm_r" => Some(20.0_f32.to_radians()),
        "forearm_l" | "forearm_r" | "weaponsocket" => Some(16.0_f32.to_radians()),
        "thigh_l" | "thigh_r" | "shin_l" | "shin_r" => Some(18.0_f32.to_radians()),
        _ => None,
    }
}

/// Clamps extreme rotations, translations, and scales on the 14 humanoid chibi bones so
/// single-shell rigs never tear, fold, or invert during exaggerated clips (`Special`, `Shoot`, `Hit`).
pub fn sanitize_chibi_pose(skeleton: &Skeleton, clip_name: &str, pose: &mut [LocalTransform]) {
    if skeleton.joint_index_by_name("Pelvis").is_none()
        || skeleton.joint_index_by_name("Head").is_none()
    {
        return;
    }
    let is_death = clip_name.eq_ignore_ascii_case("death");
    let max_trans_delta = if is_death { 0.28 } else { 0.12 };
    let count = skeleton.joints.len().min(pose.len());

    for i in 0..count {
        let joint = &skeleton.joints[i];
        let Some(max_rad) = chibi_bone_max_angle_rad(&joint.name, is_death) else {
            continue;
        };

        let rest_r = joint.rest_rotation.normalize();
        let mut cur_r = pose[i].rotation.normalize();
        if rest_r.dot(cur_r) < 0.0 {
            cur_r = -cur_r;
        }
        let delta = (rest_r.inverse() * cur_r).normalize();
        let (axis, angle) = delta.to_axis_angle();
        if angle > max_rad && axis.is_finite() && axis.length_squared() > 1e-6 {
            pose[i].rotation =
                (rest_r * glam::Quat::from_axis_angle(axis.normalize(), max_rad)).normalize();
        } else {
            pose[i].rotation = cur_r;
        }

        let trans_delta = pose[i].translation - joint.rest_translation;
        let trans_len = trans_delta.length();
        if trans_len > max_trans_delta && trans_len.is_finite() {
            pose[i].translation =
                joint.rest_translation + trans_delta * (max_trans_delta / trans_len);
        }

        let base_s = joint.rest_scale;
        pose[i].scale = Vec3::new(
            pose[i].scale.x.clamp(base_s.x * 0.88, base_s.x * 1.12),
            pose[i].scale.y.clamp(base_s.y * 0.88, base_s.y * 1.12),
            pose[i].scale.z.clamp(base_s.z * 0.88, base_s.z * 1.12),
        );
    }
}

fn normalize_sample_time(time: f32, duration: f32, looping: bool) -> f32 {
    if duration <= 1e-6 {
        return 0.0;
    }
    if looping {
        time.rem_euclid(duration)
    } else {
        time.clamp(0.0, duration)
    }
}

fn sample_vec3_track(keys: &[KeyframeVec3], time: f32) -> Vec3 {
    if keys.len() == 1 || time <= keys[0].time {
        return keys[0].value;
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return keys[last].value;
    }

    let idx = keys.partition_point(|k| k.time <= time);
    let i0 = idx.saturating_sub(1);
    let i1 = idx.min(last);
    if i0 == i1 {
        return keys[i0].value;
    }
    let dt = (keys[i1].time - keys[i0].time).max(1e-6);
    let alpha = ((time - keys[i0].time) / dt).clamp(0.0, 1.0);
    keys[i0].value.lerp(keys[i1].value, alpha)
}

fn sample_quat_track(keys: &[KeyframeQuat], time: f32) -> Quat {
    if keys.len() == 1 || time <= keys[0].time {
        return keys[0].value.normalize();
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return keys[last].value.normalize();
    }

    let idx = keys.partition_point(|k| k.time <= time);
    let i0 = idx.saturating_sub(1);
    let i1 = idx.min(last);
    if i0 == i1 {
        return keys[i0].value.normalize();
    }
    let dt = (keys[i1].time - keys[i0].time).max(1e-6);
    let alpha = ((time - keys[i0].time) / dt).clamp(0.0, 1.0);
    keys[i0]
        .value
        .normalize()
        .slerp(keys[i1].value.normalize(), alpha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_assets::{AnimationChannel, Joint};
    use glam::Mat4;
    use std::collections::HashMap;

    fn make_skeleton(n: usize) -> Skeleton {
        let mut joints = Vec::new();
        let mut node_to_joint = HashMap::new();
        for i in 0..n {
            joints.push(Joint {
                node_index: i,
                parent_index: if i == 0 { None } else { Some(i - 1) },
                name: format!("j{i}"),
                rest_translation: Vec3::ZERO,
                rest_rotation: Quat::IDENTITY,
                rest_scale: Vec3::ONE,
                inverse_bind_matrix: Mat4::IDENTITY,
            });
            node_to_joint.insert(i, i);
        }
        Skeleton {
            joints,
            node_to_joint,
        }
    }

    #[test]
    fn sample_clip_interpolates_and_wraps() {
        let skel = make_skeleton(1);
        let clip = AnimationClip {
            name: "move".to_string(),
            duration: 2.0,
            channels: vec![AnimationChannel {
                joint_index: 0,
                translations: vec![
                    KeyframeVec3 {
                        time: 0.0,
                        value: Vec3::ZERO,
                    },
                    KeyframeVec3 {
                        time: 2.0,
                        value: Vec3::new(4.0, 0.0, 0.0),
                    },
                ],
                rotations: vec![
                    KeyframeQuat {
                        time: 0.0,
                        value: Quat::IDENTITY,
                    },
                    KeyframeQuat {
                        time: 2.0,
                        value: Quat::from_rotation_y(std::f32::consts::PI),
                    },
                ],
                scales: vec![],
            }],
        };

        let mid = sample_clip(&skel, &clip, 1.0, false);
        assert!((mid[0].translation - Vec3::new(2.0, 0.0, 0.0)).length() < 1e-4);

        let wrapped = sample_clip(&skel, &clip, 3.0, true);
        assert!((wrapped[0].translation - Vec3::new(2.0, 0.0, 0.0)).length() < 1e-4);

        let clamped = sample_clip(&skel, &clip, 5.0, false);
        assert!((clamped[0].translation - Vec3::new(4.0, 0.0, 0.0)).length() < 1e-4);
    }

    #[test]
    fn sanitize_chibi_pose_clamps_extreme_special_and_shoot_rotations() {
        let mut node_to_joint = HashMap::new();
        node_to_joint.insert(0, 0);
        node_to_joint.insert(1, 1);
        node_to_joint.insert(2, 2);
        let skel = Skeleton {
            joints: vec![
                Joint {
                    node_index: 0,
                    parent_index: None,
                    name: "Pelvis".to_string(),
                    rest_translation: Vec3::ZERO,
                    rest_rotation: Quat::IDENTITY,
                    rest_scale: Vec3::ONE,
                    inverse_bind_matrix: Mat4::IDENTITY,
                },
                Joint {
                    node_index: 1,
                    parent_index: Some(0),
                    name: "Arm_L".to_string(),
                    rest_translation: Vec3::ZERO,
                    rest_rotation: Quat::IDENTITY,
                    rest_scale: Vec3::ONE,
                    inverse_bind_matrix: Mat4::IDENTITY,
                },
                Joint {
                    node_index: 2,
                    parent_index: Some(0),
                    name: "Head".to_string(),
                    rest_translation: Vec3::ZERO,
                    rest_rotation: Quat::IDENTITY,
                    rest_scale: Vec3::ONE,
                    inverse_bind_matrix: Mat4::IDENTITY,
                },
            ],
            node_to_joint,
        };
        let mut pose = vec![
            LocalTransform::IDENTITY,
            LocalTransform {
                translation: Vec3::new(0.0, 0.0, 0.50),
                rotation: Quat::from_rotation_x(-2.3),
                scale: Vec3::splat(1.8),
            },
            LocalTransform {
                translation: Vec3::ZERO,
                rotation: Quat::from_rotation_x(-0.65),
                scale: Vec3::ONE,
            },
        ];

        sanitize_chibi_pose(&skel, "Special", &mut pose);
        let (_, arm_angle) = pose[1].rotation.to_axis_angle();
        let (_, head_angle) = pose[2].rotation.to_axis_angle();
        assert!(arm_angle <= 20.0_f32.to_radians() + 1e-4, "arm_angle={arm_angle}");
        assert!(head_angle <= 13.0_f32.to_radians() + 1e-4, "head_angle={head_angle}");
        assert!(pose[1].translation.length() <= 0.12 + 1e-4);
        assert!(pose[1].scale.x <= 1.12 + 1e-4);
    }
}
