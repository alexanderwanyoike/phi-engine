use phi_core::World;

use crate::animation_command::{animator, resolve_clip};
use crate::marker_check::{at, check_markers};
use crate::{
    animator_markers_state::markers_state, AnimationError, AnimatorMarkers, ClipMarkers,
    MarkerProblem, SceneCommandResult, SceneError, SetAnimationMarkersArgs,
};

/// Replaces the markers of one clip. A bad value changes nothing.
pub(crate) fn set_markers(
    world: &mut World,
    args: SetAnimationMarkersArgs,
) -> Result<SceneCommandResult, SceneError> {
    let (entity, current) = animator(world, args.id)?;
    let model = current.model.clone();
    let file = args.from.unwrap_or_else(|| model.clone());
    let (_, clip, _) = resolve_clip(world, &file, &args.clip).map_err(unknown_clip)?;
    check_markers(&args.markers, clip.length, "markers")?;
    let markers = ClipMarkers::from_times(&args.markers);
    let mut all = world
        .get_component::<AnimatorMarkers>(entity)
        .cloned()
        .unwrap_or_default();
    all.set_clip(file, args.clip, markers);
    world.insert_component(entity, all);
    Ok(SceneCommandResult::Markers(markers_state(
        world, entity, &model,
    )))
}

/// An unknown clip is a bad value of the command, so it gives the error of a file.
fn unknown_clip(error: SceneError) -> SceneError {
    let (file, clip, available) = match error {
        SceneError::Animation(AnimationError::UnknownClip {
            clip,
            file,
            available,
        }) => (file, clip, available),
        SceneError::Animation(AnimationError::NoClips { clip, file }) => {
            (file, clip, "no clips".to_owned())
        }
        error => return error,
    };
    at(
        "clip",
        MarkerProblem::UnknownClip {
            file,
            clip,
            available,
        },
    )
}
