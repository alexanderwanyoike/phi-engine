use phi_core::{Entity, World};
use phi_scene::{Animator, AnimatorMarkers, ClockSpan, MarkerEvent, MarkerEvents, PlayingClip};

/// Writes the markers that the span of the base main clip of each entity passed. `length` gives
/// the length of a loaded clip.
pub(crate) fn marker_pass(
    world: &mut World,
    mut spans: Vec<(Entity, ClockSpan)>,
    length: impl Fn(&PlayingClip) -> Option<f32>,
) {
    spans.sort_by_key(|(entity, _)| entity.index);
    let mut events = Vec::new();
    for (entity, span) in spans {
        let (Some(animator), Some(markers)) = (
            world.get_component::<Animator>(entity),
            world.get_component::<AnimatorMarkers>(entity),
        ) else {
            continue;
        };
        let Some(main) = animator.base.main.as_ref() else {
            continue;
        };
        let (Some(clip_length), Some(clip_markers)) =
            (length(main), markers.clip(&main.file, &main.name))
        else {
            continue;
        };
        let weight = animator.base.main_weight(&length, None);
        events.extend(
            clip_markers
                .passed(span, clip_length)
                .map(|marker| MarkerEvent {
                    entity,
                    layer: None,
                    clip: main.name.clone(),
                    file: main.file.clone(),
                    name: marker.name.clone(),
                    time: marker.time,
                    weight,
                }),
        );
    }
    world.insert_resource(MarkerEvents(events));
}
