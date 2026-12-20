use phi_core::{Entity, World};
use phi_scene::{
    AnimationClip, Animator, AnimatorMarkers, ClockSpan, MarkerEvent, MarkerEvents, PlayingClip,
};

/// Writes the markers that the span of each main clip passed. A span has its entity and its part,
/// which is 0 for the base and 1 or more for the layers from the bottom up. `clip` gives the
/// length and the version of a loaded clip.
pub(crate) fn marker_pass(
    world: &mut World,
    mut spans: Vec<(Entity, usize, ClockSpan)>,
    clip: impl Fn(&PlayingClip) -> Option<(f32, u32)>,
) {
    let length = |playing: &PlayingClip| clip(playing).map(|(length, _)| length);
    spans.sort_by_key(|&(entity, part, _)| (entity.index, part));
    let mut events = Vec::new();
    for (entity, part, span) in spans {
        let Some(animator) = world.get_component::<Animator>(entity) else {
            continue;
        };
        let (layer, playback, layer_weight) = match part.checked_sub(1) {
            None => (None, &animator.base, 1.0),
            Some(index) => {
                let layer = &animator.layers()[index];
                (
                    Some(layer.name().to_owned()),
                    &layer.playback,
                    layer.weight(),
                )
            }
        };
        let Some(main) = playback.main.clone() else {
            continue;
        };
        let weight = playback.main_weight(length, None) * layer_weight;
        let marked = world
            .get_component::<AnimatorMarkers>(entity)
            .is_some_and(|markers| markers.clip(&main.file, &main.name).is_some());
        if !marked {
            continue;
        }
        let left = AnimationClip::left_its_file(world, &main.file, &main.name);
        let Some(markers) = world.get_component_mut::<AnimatorMarkers>(entity) else {
            continue;
        };
        let Some(clip_markers) = markers.clip(&main.file, &main.name) else {
            continue;
        };
        if left {
            if markers.warn_missing(&main.file, &main.name) {
                tracing::warn!(
                    "{}: the clip {} is not in the file after the reload. Its markers do not fire.",
                    main.file,
                    main.name
                );
            }
            continue;
        }
        let Some((clip_length, version)) = clip(&main) else {
            continue;
        };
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
                    clip: main.name.clone(),
                    file: main.file.clone(),
                    name: marker.name.clone(),
                    time: marker.time,
                    weight,
                }),
        );
        if !after_end.is_empty() && markers.warn_after_end(main.clip, version) {
            for marker in after_end {
                tracing::warn!(
                    "{}: the clip {} is now {clip_length} seconds long. Its marker {} at {} \
                     seconds is after the end and does not fire.",
                    main.file,
                    main.name,
                    marker.name,
                    marker.time
                );
            }
        }
    }
    world.insert_resource(MarkerEvents(events));
}
