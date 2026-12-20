use phi_core::{Entity, World};
use phi_scene::{
    AnimationClip, Animator, AnimatorMarkers, ClockSpan, MarkerEvent, MarkerEvents, ModelPath,
    PlayingClip,
};

/// Writes the markers that the span of the base main clip of each entity passed. `clip` gives
/// the length and the version of a loaded clip.
pub(crate) fn marker_pass(
    world: &mut World,
    mut spans: Vec<(Entity, ClockSpan)>,
    clip: impl Fn(&PlayingClip) -> Option<(f32, u32)>,
) {
    let length = |playing: &PlayingClip| clip(playing).map(|(length, _)| length);
    spans.sort_by_key(|(entity, _)| entity.index);
    let mut events = Vec::new();
    for (entity, span) in spans {
        let Some(animator) = world.get_component::<Animator>(entity) else {
            continue;
        };
        let Some(main) = animator.base.main.as_ref() else {
            continue;
        };
        let Some(clip_markers) = world
            .get_component::<AnimatorMarkers>(entity)
            .and_then(|markers| markers.clip(&main.file, &main.name))
        else {
            continue;
        };
        let (handle, name, file) = (main.clip, main.name.clone(), main.file.clone());
        if AnimationClip::left_its_file(world, &file, &name) {
            warn_missing(world, entity, &file, &name);
            continue;
        }
        let Some((clip_length, version)) = clip(main) else {
            continue;
        };
        let weight = animator.base.main_weight(length, None);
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
                    layer: None,
                    clip: name.clone(),
                    file: file.clone(),
                    name: marker.name.clone(),
                    time: marker.time,
                    weight,
                }),
        );
        let warn = !after_end.is_empty()
            && world
                .get_component_mut::<AnimatorMarkers>(entity)
                .is_some_and(|markers| markers.warn_after_end(handle, version));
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
    world.insert_resource(MarkerEvents(events));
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
