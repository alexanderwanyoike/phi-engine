use std::collections::BTreeMap;

use gltf::animation::Property;
use phi_asset::{AssetError, AssetPath, LoadContext};

use crate::{AnimationClip, BonePathId, BoneTrack, Model};

use super::invalid;

mod channel;

pub(super) type TargetPaths = BTreeMap<usize, Vec<(BonePathId, String)>>;

/// One source node can have different name paths in the scenes of the same file.
pub(super) fn collect_paths(
    model: &Model,
    node_indices: &BTreeMap<usize, usize>,
    paths: &mut TargetPaths,
) {
    for (&source, &index) in node_indices {
        let node = &model.nodes()[index];
        let targets = paths.entry(source).or_default();
        if !targets.iter().any(|(id, _)| *id == node.bone_path) {
            targets.push((node.bone_path, node.name_path.clone()));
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
    for animation in file.animations() {
        let label = format!("Animation{}", animation.index());
        let name = animation
            .name()
            .map(str::to_owned)
            .unwrap_or_else(|| label.clone());
        let labelled = file_path
            .with_label(&label)
            .map_err(|error| invalid(&file_path, error))?;
        let clip = read_clip(animation, buffers, paths, &name)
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
    name: &str,
) -> Result<AnimationClip, String> {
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
    let mut tracks = BTreeMap::new();
    for (source, track) in by_node {
        let targets = paths
            .get(&source)
            .ok_or_else(|| format!("Node{source} is not part of a scene"))?;
        for (id, name_path) in targets {
            let mut track = track.clone();
            track.path = name_path.clone();
            if tracks.insert(*id, track).is_some() {
                return Err(format!(
                    "More than one animated node has the name path {name_path}"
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
