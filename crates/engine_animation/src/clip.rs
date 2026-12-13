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

    pose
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
}
