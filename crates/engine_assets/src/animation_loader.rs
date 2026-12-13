//! glTF animation clip loader extracting joint translation, rotation, and scale channels.

use crate::model_loader::{extract_skeleton, Skeleton};
use crate::AssetError;
use glam::{Quat, Vec3};
use gltf::animation::util::ReadOutputs;
use std::collections::HashMap;
use std::path::Path;

/// Single `Vec3` keyframe (translation or scale).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyframeVec3 {
    pub time: f32,
    pub value: Vec3,
}

/// Single `Quat` keyframe (rotation).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyframeQuat {
    pub time: f32,
    pub value: Quat,
}

/// Keyframed transform channels targeting a single skeletal joint.
#[derive(Debug, Clone, Default)]
pub struct AnimationChannel {
    pub joint_index: usize,
    pub translations: Vec<KeyframeVec3>,
    pub rotations: Vec<KeyframeQuat>,
    pub scales: Vec<KeyframeVec3>,
}

/// Named skeletal animation clip extracted from glTF.
#[derive(Debug, Clone)]
pub struct AnimationClip {
    pub name: String,
    pub duration: f32,
    pub channels: Vec<AnimationChannel>,
}

/// Loads all animation clips from a `.glb` / `.gltf` file on disk.
pub fn load_animations_from_glb(path: impl AsRef<Path>) -> Result<Vec<AnimationClip>, AssetError> {
    let (document, buffers, _) = gltf::import(path.as_ref())?;
    let skeleton = extract_skeleton(&document, &buffers);
    Ok(parse_animations_from_doc(
        &document,
        &buffers,
        skeleton.as_ref(),
    ))
}

/// Loads all animation clips from an in-memory `.glb` byte slice.
pub fn load_animations_from_slice(
    bytes: &[u8],
    skeleton: Option<&Skeleton>,
) -> Result<Vec<AnimationClip>, AssetError> {
    let (document, buffers, _) = gltf::import_slice(bytes)?;
    let extracted_skel;
    let skel_ref = match skeleton {
        Some(s) => Some(s),
        None => {
            extracted_skel = extract_skeleton(&document, &buffers);
            extracted_skel.as_ref()
        }
    };
    Ok(parse_animations_from_doc(&document, &buffers, skel_ref))
}

pub(crate) fn parse_animations_from_doc(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
    skeleton: Option<&Skeleton>,
) -> Vec<AnimationClip> {
    let mut clips = Vec::new();

    for (anim_idx, anim) in document.animations().enumerate() {
        let name = anim
            .name()
            .map(ToString::to_string)
            .unwrap_or_else(|| format!("clip_{anim_idx}"));

        let mut duration: f32 = 0.0;
        let mut channel_map: HashMap<usize, AnimationChannel> = HashMap::new();

        for channel in anim.channels() {
            let node_index = channel.target().node().index();
            let joint_index = match skeleton {
                Some(skel) => match skel.node_to_joint.get(&node_index) {
                    Some(&idx) => idx,
                    None => continue,
                },
                None => node_index,
            };

            let reader =
                channel.reader(|buffer| buffers.get(buffer.index()).map(|d| d.0.as_slice()));
            let Some(inputs_iter) = reader.read_inputs() else {
                continue;
            };
            let inputs: Vec<f32> = inputs_iter.collect();
            if let Some(&last_t) = inputs.last() {
                duration = duration.max(last_t);
            }

            let entry = channel_map
                .entry(joint_index)
                .or_insert_with(|| AnimationChannel {
                    joint_index,
                    ..Default::default()
                });

            match reader.read_outputs() {
                Some(ReadOutputs::Translations(iter)) => {
                    for (t, v) in inputs.iter().copied().zip(iter) {
                        entry.translations.push(KeyframeVec3 {
                            time: t,
                            value: Vec3::from_array(v),
                        });
                    }
                }
                Some(ReadOutputs::Rotations(rot)) => {
                    for (t, q) in inputs.iter().copied().zip(rot.into_f32()) {
                        entry.rotations.push(KeyframeQuat {
                            time: t,
                            value: Quat::from_array(q).normalize(),
                        });
                    }
                }
                Some(ReadOutputs::Scales(iter)) => {
                    for (t, s) in inputs.iter().copied().zip(iter) {
                        entry.scales.push(KeyframeVec3 {
                            time: t,
                            value: Vec3::from_array(s),
                        });
                    }
                }
                _ => {}
            }
        }

        let mut channels: Vec<AnimationChannel> = channel_map.into_values().collect();
        channels.sort_by_key(|c| c.joint_index);

        clips.push(AnimationClip {
            name,
            duration,
            channels,
        });
    }

    clips
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_loader::test_helpers::build_test_glb;

    #[test]
    fn loads_animation_channels_from_glb() {
        let mut bin = Vec::new();
        let times: [f32; 2] = [0.0, 1.0];
        let trans: [[f32; 3]; 2] = [[0.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
        let rots: [[f32; 4]; 2] = [
            Quat::IDENTITY.to_array(),
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2).to_array(),
        ];

        let t_off = bin.len();
        for t in times {
            bin.extend_from_slice(&t.to_le_bytes());
        }
        let tr_off = bin.len();
        for v in trans {
            for f in v {
                bin.extend_from_slice(&f.to_le_bytes());
            }
        }
        let r_off = bin.len();
        for q in rots {
            for f in q {
                bin.extend_from_slice(&f.to_le_bytes());
            }
        }

        let json = format!(
            r#"{{
  "asset": {{"version": "2.0"}},
  "nodes": [{{"name": "root"}}],
  "skins": [{{"joints": [0]}}],
  "animations": [{{
    "name": "walk",
    "samplers": [
      {{"input": 0, "output": 1, "interpolation": "LINEAR"}},
      {{"input": 0, "output": 2, "interpolation": "LINEAR"}}
    ],
    "channels": [
      {{"sampler": 0, "target": {{"node": 0, "path": "translation"}}}},
      {{"sampler": 1, "target": {{"node": 0, "path": "rotation"}}}}
    ]
  }}],
  "buffers": [{{"byteLength": {}}}],
  "bufferViews": [
    {{"buffer": 0, "byteOffset": {}, "byteLength": 8}},
    {{"buffer": 0, "byteOffset": {}, "byteLength": 24}},
    {{"buffer": 0, "byteOffset": {}, "byteLength": 32}}
  ],
  "accessors": [
    {{"bufferView": 0, "componentType": 5126, "count": 2, "type": "SCALAR", "min": [0.0], "max": [1.0]}},
    {{"bufferView": 1, "componentType": 5126, "count": 2, "type": "VEC3"}},
    {{"bufferView": 2, "componentType": 5126, "count": 2, "type": "VEC4"}}
  ]
}}"#,
            bin.len(),
            t_off,
            tr_off,
            r_off
        );

        let glb = build_test_glb(&json, &bin);
        let clips = load_animations_from_slice(&glb, None).expect("parse animations");
        assert_eq!(clips.len(), 1);
        let clip = &clips[0];
        assert_eq!(clip.name, "walk");
        assert!((clip.duration - 1.0).abs() < 1e-5);
        assert_eq!(clip.channels.len(), 1);
        assert_eq!(clip.channels[0].joint_index, 0);
        assert_eq!(clip.channels[0].translations.len(), 2);
        assert_eq!(clip.channels[0].rotations.len(), 2);
    }
}
