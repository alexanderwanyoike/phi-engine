use std::collections::{BTreeMap, BTreeSet};

use phi_asset::{AssetError, AssetPath};
use phi_core::{normalized_rotation, Transform3D};

use crate::gltf_clip_names::animation_name;
use crate::gltf_loader::animations::{bind_tracks, source_tracks, TargetPaths};
use crate::gltf_loader::invalid;
use crate::model_report::{display_scale, scales_differ};
use crate::{
    BoneTrack, Interpolation, Keyframes, ModelClipReport, ModelInterpolationReport,
    ModelRootMotionReport,
};

use super::nodes::SourceNodes;
use super::skins::InspectedSkin;

pub(super) fn read(
    file: &gltf::Gltf,
    buffers: &[Vec<u8>],
    paths: &TargetPaths,
    nodes: &SourceNodes,
    skins: &[InspectedSkin],
    path: &AssetPath,
    warnings: &mut Vec<String>,
) -> Result<Vec<ModelClipReport>, AssetError> {
    let clip_only = skins.is_empty() && file.meshes().next().is_none();
    let mut checked_scales = BTreeSet::new();
    file.animations()
        .map(|animation| {
            let label = format!("Animation{}", animation.index());
            let name = animation_name(animation.index(), animation.name());
            let labelled = path.with_label(&label).map_err(|error| invalid(path, error))?;
            if animation.name().is_none() {
                warnings.push(format!("{label} has no name in the file."));
            }
            let (tracks, length) = source_tracks(animation, buffers)
                .map_err(|error| invalid(&labelled, format!("{name}: {error}")))?;
            bind_tracks(&tracks, length, paths, &nodes.hierarchy, &name)
                .map_err(|error| invalid(&labelled, format!("{name}: {error}")))?;
            let mut stats = ClipStats::default();
            for track in tracks.values() {
                stats.add(track.translation.as_ref());
                stats.add(track.rotation.as_ref());
                stats.add(track.scale.as_ref());
            }
            stats.times.sort_by(f32::total_cmp);
            stats.times.dedup();
            let fps = frames_per_second(&stats.times);
            if let Some(step_fps) = stats.dense_step_fps {
                warnings.push(format!("{name}: STEP keys at {step_fps:.0} fps show {step_fps:.0} poses each second. Use LINEAR keys."));
            }
            let roots = if clip_only {
                let roots = clip_roots(nodes, &tracks);
                warn_clip_scales(nodes, &roots, &mut checked_scales, warnings);
                roots.into_iter()
                    .filter(|index| tracks[index].translation.is_some())
                    .map(|index| ("clip-only", index))
                    .collect()
            } else {
                skins.iter().flat_map(|skin| {
                    skin.root_joints.iter().map(|&index| (skin.report.label.as_str(), index))
                }).collect()
            };
            let root_motion = root_motion(nodes, roots, &tracks)
                .map_err(|error| invalid(&labelled, error))?;
            for motion in &root_motion {
                if motion.distance > f64::from(0.05_f32) {
                    let subject = if root_motion.len() > 1 {
                        format!("{name} ({})", motion.skin)
                    } else {
                        name.clone()
                    };
                    warnings.push(format!(
                        "{subject}: the root bone {} moves {:.2} m. Phi plays root motion as the file gives it. Make locomotion clips in place.",
                        motion.joint, motion.distance
                    ));
                }
            }
            Ok(ModelClipReport {
                label,
                name,
                length,
                keys: stats.times.len(),
                fps,
                interpolation: stats.interpolation.into_iter().collect(),
                root_motion,
            })
        })
        .collect()
}

#[derive(Default)]
struct ClipStats {
    times: Vec<f32>,
    interpolation: BTreeSet<ModelInterpolationReport>,
    dense_step_fps: Option<f64>,
}

impl ClipStats {
    fn add<T>(&mut self, keys: Option<&Keyframes<T>>) {
        let Some(keys) = keys else { return };
        self.times.extend(keys.times.iter().copied());
        self.interpolation.insert(match keys.interpolation {
            Interpolation::Linear => ModelInterpolationReport::Linear,
            Interpolation::Step => ModelInterpolationReport::Step,
            Interpolation::CubicSpline => ModelInterpolationReport::CubicSpline,
        });
        if keys.interpolation == Interpolation::Step && keys.times.len() >= 3 {
            if let Some(fps) = frames_per_second(&keys.times) {
                let gap = fps.recip();
                // Dense, regularly spaced samples are different from sparse held poses.
                if fps >= 23.9
                    && keys.times.windows(2).all(|pair| {
                        (f64::from(pair[1]) - f64::from(pair[0]) - gap).abs() <= gap * 0.1
                    })
                {
                    self.dense_step_fps = Some(self.dense_step_fps.map_or(fps, |old| old.max(fps)));
                }
            }
        }
    }
}

fn frames_per_second(times: &[f32]) -> Option<f64> {
    let mut gaps: Vec<_> = times
        .windows(2)
        .map(|pair| f64::from(pair[1]) - f64::from(pair[0]))
        .filter(|&gap| gap > 0.0)
        .collect();
    if gaps.is_empty() {
        return None;
    }
    gaps.sort_by(f64::total_cmp);
    let middle = gaps.len() / 2;
    let median = if gaps.len().is_multiple_of(2) {
        (gaps[middle - 1] + gaps[middle]) / 2.0
    } else {
        gaps[middle]
    };
    Some(median.recip())
}

fn clip_roots(nodes: &SourceNodes, tracks: &BTreeMap<usize, BoneTrack>) -> Vec<usize> {
    tracks
        .keys()
        .copied()
        .filter(|&node| {
            !nodes.paths[node]
                .iter()
                .take_while(|&&ancestor| ancestor != node)
                .any(|ancestor| tracks.contains_key(ancestor))
        })
        .collect()
}

fn warn_clip_scales(
    nodes: &SourceNodes,
    roots: &[usize],
    checked: &mut BTreeSet<usize>,
    warnings: &mut Vec<String>,
) {
    for &root in roots {
        for &node in &nodes.paths[root] {
            if checked.insert(node) {
                let scale = nodes.local_scale(node);
                if scales_differ(scale, [1.0; 3]) {
                    warnings.push(format!(
                        "Clip-only skeleton: node {} has a scale of {}. Phi expects metres and a scale of 1.",
                        nodes.reports[node].name, display_scale(scale)
                    ));
                }
            }
        }
    }
}

fn root_motion(
    nodes: &SourceNodes,
    roots: Vec<(&str, usize)>,
    tracks: &BTreeMap<usize, BoneTrack>,
) -> Result<Vec<ModelRootMotionReport>, String> {
    roots
        .into_iter()
        .map(|(skin, joint)| {
            let start = nodes.world(joint, |index, rest| {
                endpoint(rest, tracks.get(&index), false)
            })?;
            let end = nodes.world(joint, |index, rest| {
                endpoint(rest, tracks.get(&index), true)
            })?;
            let delta = end.translation - start.translation;
            let distance = delta.x.hypot(delta.z);
            if !distance.is_finite() {
                return Err(format!("Node{joint} has nonfinite root motion"));
            }
            Ok(ModelRootMotionReport {
                skin: skin.to_owned(),
                joint: nodes.reports[joint].name.clone(),
                distance,
            })
        })
        .collect()
}

fn endpoint(
    mut rest: Transform3D,
    track: Option<&BoneTrack>,
    end: bool,
) -> Result<Transform3D, String> {
    let Some(track) = track else { return Ok(rest) };
    if let Some(keys) = &track.translation {
        rest.position = end_value(keys, end);
    }
    if let Some(keys) = &track.scale {
        rest.scale = end_value(keys, end);
    }
    if let Some(keys) = &track.rotation {
        rest.rotation = normalized_rotation(end_value(keys, end)).ok_or("invalid root rotation")?;
    }
    Ok(rest)
}

// At the clip's earliest and latest times, each channel uses its own end key.
fn end_value<T: Copy>(keys: &Keyframes<T>, end: bool) -> T {
    let index = if end { keys.times.len() - 1 } else { 0 };
    let value = if keys.interpolation == Interpolation::CubicSpline {
        index * 3 + 1
    } else {
        index
    };
    keys.values[value]
}
