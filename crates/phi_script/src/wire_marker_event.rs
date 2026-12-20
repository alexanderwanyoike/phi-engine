use phi_core::{EntityHashMap, World};
use phi_scene::{MarkerEvents, ModelPath};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct WireMarkerEvent<'a> {
    /// The script id of the animator entity.
    pub id: i64,
    pub name: &'a str,
    pub clip: &'a str,
    pub clip_file: &'a ModelPath,
    pub layer: Option<&'a str>,
    pub time: f32,
    pub weight: f32,
}

/// The marker events of the last fixed step, in their order. Events of a dead animator are left
/// out.
pub(crate) fn read_marker_events<'a>(
    world: &'a World,
    ids: &EntityHashMap<i64>,
) -> Vec<WireMarkerEvent<'a>> {
    let Some(events) = world.get_resource::<MarkerEvents>() else {
        return Vec::new();
    };
    events
        .0
        .iter()
        .filter(|event| world.is_alive(event.entity))
        .filter_map(|event| {
            Some(WireMarkerEvent {
                id: *ids.get(&event.entity)?,
                name: &event.name,
                clip: &event.clip,
                clip_file: &event.file,
                layer: event.layer.as_deref(),
                time: event.time,
                weight: event.weight,
            })
        })
        .collect()
}
