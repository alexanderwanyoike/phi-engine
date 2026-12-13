use phi_core::World;

use super::{ordered_roots, SceneDocument, SCENE_VERSION};
use crate::components::{Camera2D, Camera3D, DirectionalLight, PostProcessSettings};
use crate::export_siblings::{export_siblings, validate_export_attachments};
use crate::{Environment, SceneError};

/// Writes the live scene, including mesh asset paths.
/// # Errors
/// Returns an error if a mesh handle does not name a primitive, or if a live bone attachment
/// cannot be represented by the scene file.
pub fn export_scene(world: &World) -> Result<SceneDocument, SceneError> {
    validate_export_attachments(world)?;
    let default_layers = crate::ViewLayerNames::default();
    let view_layers = world
        .get_resource::<crate::ViewLayerNames>()
        .unwrap_or(&default_layers);
    Ok(SceneDocument {
        version: SCENE_VERSION,
        camera2d: world
            .get_resource::<Camera2D>()
            .copied()
            .unwrap_or_default()
            .to_file(view_layers)?,
        camera3d: world
            .get_resource::<Camera3D>()
            .copied()
            .unwrap_or_default()
            .to_file(view_layers)?,
        directional_light: world
            .get_resource::<DirectionalLight>()
            .copied()
            .unwrap_or_default(),
        environment: crate::EnvironmentFile {
            lighting: world
                .get_resource::<Environment>()
                .copied()
                .unwrap_or_default(),
            screen_effects: world
                .get_resource::<crate::ScreenEffects>()
                .and_then(|effects| effects.scene.clone()),
        },
        post_process: world
            .get_resource::<PostProcessSettings>()
            .copied()
            .unwrap_or_default(),
        entities: export_siblings(world, &ordered_roots(world), None)?,
    })
}
