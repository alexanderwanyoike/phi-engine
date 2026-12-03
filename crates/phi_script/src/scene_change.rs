use phi_scene::SceneDocument;

/// The resource that keeps the scene that the scripts asked for in this frame. The scene
/// changes after the update step.
pub(crate) struct SceneChange(pub SceneDocument);
