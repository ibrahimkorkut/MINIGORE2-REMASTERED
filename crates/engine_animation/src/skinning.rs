//! Hierarchical bone world transform computation and GPU matrix palette generation.

use crate::skeleton::{LocalTransform, MAX_JOINTS};
use engine_assets::Skeleton;
use glam::Mat4;

/// Computes column-major 4x4 skinning matrices `world_matrix * inverse_bind_matrix`
/// for up to 64 joints. Unused slots are filled with identity matrices.
pub fn compute_skin_matrices(skeleton: &Skeleton, pose: &[LocalTransform]) -> [[f32; 16]; MAX_JOINTS] {
    let identity_cols = Mat4::IDENTITY.to_cols_array();
    let mut palette = [identity_cols; MAX_JOINTS];

    let joint_count = skeleton.joints.len().min(MAX_JOINTS);
    if joint_count == 0 {
        return palette;
    }

    let mut world_mats = vec![Mat4::IDENTITY; joint_count];
    let mut computed = vec![false; joint_count];

    for idx in 0..joint_count {
        resolve_world_matrix(idx, skeleton, pose, &mut world_mats, &mut computed);
    }

    for idx in 0..joint_count {
        let skin_mat = world_mats[idx] * skeleton.joints[idx].inverse_bind_matrix;
        palette[idx] = skin_mat.to_cols_array();
    }

    palette
}

fn resolve_world_matrix(
    idx: usize,
    skeleton: &Skeleton,
    pose: &[LocalTransform],
    world_mats: &mut [Mat4],
    computed: &mut [bool],
) -> Mat4 {
    if computed[idx] {
        return world_mats[idx];
    }

    let local = pose
        .get(idx)
        .copied()
        .unwrap_or_else(|| LocalTransform {
            translation: skeleton.joints[idx].rest_translation,
            rotation: skeleton.joints[idx].rest_rotation,
            scale: skeleton.joints[idx].rest_scale,
        })
        .to_mat4();

    let world = match skeleton.joints[idx].parent_index {
        Some(parent) if parent < world_mats.len() && parent != idx => {
            let parent_world =
                resolve_world_matrix(parent, skeleton, pose, world_mats, computed);
            parent_world * local
        }
        _ => local,
    };

    world_mats[idx] = world;
    computed[idx] = true;
    world
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_assets::Joint;
    use glam::{Quat, Vec3};
    use std::collections::HashMap;

    #[test]
    fn skin_matrices_propagate_parent_child_hierarchy() {
        let mut node_to_joint = HashMap::new();
        node_to_joint.insert(0, 0);
        node_to_joint.insert(1, 1);

        let skeleton = Skeleton {
            joints: vec![
                Joint {
                    node_index: 0,
                    parent_index: None,
                    name: "root".to_string(),
                    rest_translation: Vec3::ZERO,
                    rest_rotation: Quat::IDENTITY,
                    rest_scale: Vec3::ONE,
                    inverse_bind_matrix: Mat4::IDENTITY,
                },
                Joint {
                    node_index: 1,
                    parent_index: Some(0),
                    name: "arm".to_string(),
                    rest_translation: Vec3::new(0.0, 2.0, 0.0),
                    rest_rotation: Quat::IDENTITY,
                    rest_scale: Vec3::ONE,
                    inverse_bind_matrix: Mat4::from_translation(Vec3::new(0.0, -2.0, 0.0)),
                },
            ],
            node_to_joint,
        };

        let pose = vec![
            LocalTransform {
                translation: Vec3::new(5.0, 0.0, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
            LocalTransform {
                translation: Vec3::new(0.0, 2.0, 0.0),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
        ];

        let palette = compute_skin_matrices(&skeleton, &pose);
        let child_mat = Mat4::from_cols_array(&palette[1]);
        let transformed = child_mat.transform_point3(Vec3::new(0.0, 2.0, 0.0));
        assert!((transformed - Vec3::new(5.0, 2.0, 0.0)).length() < 1e-5);

        let unused = Mat4::from_cols_array(&palette[10]);
        assert_eq!(unused, Mat4::IDENTITY);
    }
}
