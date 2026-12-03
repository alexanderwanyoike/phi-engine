use phi_scene::SceneDocument;

/// The step phase in which the scripts end their scene.
pub(crate) const END_SCENE_PHASE: &str = "end_scene";

/// The resource that keeps the scene that the scripts asked for. The scene changes at the
/// start of the next frame, so the last frame of the old scene and the first frame of the new
/// scene each show all their elements.
pub(crate) struct SceneChange(pub SceneDocument);
