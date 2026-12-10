use std::collections::BTreeMap;

use gltf::animation::Property;
use phi_asset::{AssetError, AssetPath, LoadContext};

use crate::{gltf_clip_names::animation_name, AnimationClip, BonePathId, BoneTrack, Model};

use super::invalid;

mod channel;
mod source_hierarchy;

pub(super) use source_hierarchy::SourceHierarchy;

pub(super) struct TargetPath {
    id: BonePathId,
    name: String,
    ambiguous: bool,
}

pub(super) type TargetPaths = BTreeMap<usize, Vec<TargetPath>>;

/// One source node can have different name paths in the scenes of the same file.
pub(super) fn collect_paths(
    model: &Model,
    node_indices: &BTreeMap<usize, usize>,
    paths: &mut TargetPaths,
) {
    let mut counts = BTreeMap::new();
    for node in model.nodes() {
        *counts.entry(node.bone_path).or_insert(0_usize) += 1;
    }
    for (&source, &index) in node_indices {
        let node = &model.nodes()[index];
        let targets = paths.entry(source).or_default();
        let ambiguous = counts[&node.bone_path] > 1;
        if let Some(target) = targets
            .iter_mut()
            .find(|target| target.id == node.bone_path)
        {
            target.ambiguous |= ambiguous;
        } else {
            targets.push(TargetPath {
                id: node.bone_path,
                name: node.name_path.clone(),
                ambiguous,
            });
        }
    }
}

pub(super) fn read(
    file: &gltf::Gltf,
    buffers: &[Vec<u8>],
    paths: &TargetPaths,
    context: &mut LoadContext,
) -> Result<Vec<(String, AssetPath)>, AssetError> {
    let file_path = context.path().clone();
    let mut clips = Vec::new();
    if file.animations().next().is_none() {
        return Ok(clips);
    }
    let hierarchy = SourceHierarchy::new(file);
    for animation in file.animations() {
        let label = format!("Animation{}", animation.index());
        let name = animation_name(animation.index(), animation.name());
        let labelled = file_path
            .with_label(&label)
            .map_err(|error| invalid(&file_path, error))?;
        let clip = read_clip(animation, buffers, paths, &hierarchy, &name)
            .map_err(|error| invalid(&labelled, format!("{name}: {error}")))?;
        clips.push((name, labelled));
        context
            .add_label(&label, clip)
            .map_err(|error| invalid(&file_path, error))?;
    }
    Ok(clips)
}

fn read_clip(
    animation: gltf::Animation<'_>,
    buffers: &[Vec<u8>],
    paths: &TargetPaths,
    hierarchy: &SourceHierarchy,
    name: &str,
) -> Result<AnimationClip, String> {
    let (by_node, length) = source_tracks(animation, buffers)?;
    bind_tracks(&by_node, length, paths, hierarchy, name)
}

pub(super) fn source_tracks(
    animation: gltf::Animation<'_>,
    buffers: &[Vec<u8>],
) -> Result<(BTreeMap<usize, BoneTrack>, f32), String> {
    let mut by_node = BTreeMap::<usize, BoneTrack>::new();
    let mut length = 0.0_f32;
    for channel in animation.channels() {
        if channel.target().property() == Property::MorphTargetWeights {
            continue;
        }
        let node = channel.target().node().index();
        let track = by_node.entry(node).or_default();
        length = length.max(channel::read(channel, buffers, track)?);
    }
    Ok((by_node, length))
}

pub(super) fn bind_tracks(
    by_node: &BTreeMap<usize, BoneTrack>,
    length: f32,
    paths: &TargetPaths,
    hierarchy: &SourceHierarchy,
    name: &str,
) -> Result<AnimationClip, String> {
    let mut tracks = BTreeMap::new();
    for (&source, track) in by_node {
        let unplaced;
        let targets = if let Some(paths) = paths.get(&source) {
            paths.as_slice()
        } else {
            unplaced = [hierarchy.path(source)?];
            &unplaced
        };
        for target in targets {
            if target.ambiguous {
                return Err(format!(
                    "An animated node has an ambiguous name path {}",
                    target.name
                ));
            }
            let mut track = track.clone();
            track.path = target.name.clone();
            if tracks.insert(target.id, track).is_some() {
                return Err(format!(
                    "More than one animated node has the name path {}",
                    target.name
                ));
            }
        }
    }
    Ok(AnimationClip {
        name: name.to_owned(),
        length,
        tracks,
    })
}
