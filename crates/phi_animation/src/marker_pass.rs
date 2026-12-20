use std::collections::BTreeSet;
use std::sync::Arc;

use phi_asset::{AssetError, AssetServer, Handle};
use phi_core::{Entity, World};
use phi_scene::{
    AnimationClip, AnimationLayer, Animator, AnimatorMarkers, ClockSpan, MarkerEvent, MarkerEvents,
    ModelPath, PlayingClip,
};

/// Writes the markers that the span of each main clip passed. A span has its entity and its part,
/// which is 0 for the base and 1 or more for the layers from the bottom up. `clip` gives a loaded
/// clip and its version.
pub(crate) fn marker_pass(
    world: &mut World,
    mut spans: Vec<(Entity, usize, ClockSpan)>,
    clip: impl Fn(&PlayingClip) -> Option<(Arc<AnimationClip>, u32)>,
) {
    let length = |playing: &PlayingClip| clip(playing).map(|(clip, _)| clip.length);
    spans.sort_by_key(|&(entity, part, _)| (entity.index, part));
    // The list keeps its memory from step to step. Each step starts with no events.
    let mut events = std::mem::take(&mut world.resource_or_default::<MarkerEvents>().0);
    events.clear();
    for (entity, part, span) in spans {
        let Some(animator) = world.get_component::<Animator>(entity) else {
            continue;
        };
        let (layer, playback) = match part.checked_sub(1) {
            None => (None, &animator.base),
            Some(index) => {
                let layer = &animator.layers()[index];
                (Some(layer), &layer.playback)
            }
        };
        let Some(main) = playback.main.as_ref() else {
            continue;
        };
        let Some(clip_markers) = world
            .get_component::<AnimatorMarkers>(entity)
            .and_then(|markers| markers.clip(&main.file, &main.name))
        else {
            continue;
        };
        let Some((loaded, version)) = clip(main) else {
            continue;
        };
        let (handle, name, file) = (main.clip, main.name.clone(), main.file.clone());
        if left_its_file(world, main, &loaded) {
            warn_missing(world, entity, &file, &name);
            continue;
        }
        let clip_length = loaded.length;
        let layer_weight = layer.map_or(1.0, AnimationLayer::weight);
        let weight = playback.main_weight(length, None) * layer_weight;
        let layer = layer.map(|layer| layer.name().to_owned());
        let after_end: Vec<_> = clip_markers
            .iter()
            .filter(|marker| marker.time > clip_length)
            .cloned()
            .collect();
        events.extend(
            clip_markers
                .passed(span, clip_length)
                .map(|marker| MarkerEvent {
                    entity,
                    layer: layer.clone(),
                    clip: name.clone(),
                    file: file.clone(),
                    name: marker.name.clone(),
                    time: marker.time,
                    weight,
                }),
        );
        let warn = !after_end.is_empty()
            && world
                .resource_or_default::<WarnedAfterEnd>()
                .0
                .insert((handle, version));
        if warn {
            for marker in after_end {
                tracing::warn!(
                    "{file}: the clip {name} is now {clip_length} seconds long. Its marker {} at \
                     {} seconds is after the end and does not fire.",
                    marker.name,
                    marker.time
                );
            }
        }
    }
    world.resource_or_default::<MarkerEvents>().0 = events;
}

/// The clip versions that the "after the end" warning was given for, in all animators.
#[derive(Default)]
struct WarnedAfterEnd(BTreeSet<(Handle<AnimationClip>, u32)>);

/// The asset store keeps the last ready value of a clip that a reload took away. A reload can
/// also give the label of the clip to another clip of the file.
fn left_its_file(world: &World, main: &PlayingClip, loaded: &AnimationClip) -> bool {
    let label_gone = world
        .get_resource::<AssetServer>()
        .and_then(|server| server.load_error(main.clip))
        .is_some_and(|error| matches!(error, AssetError::UnknownLabel { .. }));
    label_gone || loaded.name != main.name
}

fn warn_missing(world: &mut World, entity: Entity, file: &ModelPath, name: &str) {
    let first = world
        .get_component_mut::<AnimatorMarkers>(entity)
        .is_some_and(|markers| markers.warn_missing(file, name));
    if first {
        tracing::warn!(
            "{file}: the clip {name} is not in the file after the reload. Its markers do not fire."
        );
    }
}
