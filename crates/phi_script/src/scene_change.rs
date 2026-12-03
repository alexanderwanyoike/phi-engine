use phi_scene::SceneDocument;

/// The resource that keeps the scene that the scripts asked for. The scene changes at the
/// start of the next frame.
pub(crate) struct SceneChange(pub SceneDocument);
