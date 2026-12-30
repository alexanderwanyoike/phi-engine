use phi_core::World;

use super::{ordered_roots, SceneDocument, SCENE_VERSION};
use crate::components::{Camera2D, Camera3D, DirectionalLight, PostProcessSettings};
use crate::export_siblings::{export_siblings, validate_export_attachments};
use crate::physics::BodiesAbove;
use crate::{Environment, SceneError};

/// Writes the live scene, including mesh asset paths.
/// # Errors
/// Returns an error if a mesh handle does not name a primitive, if a live bone attachment
/// cannot be represented by the scene file, or if the loader would refuse a physics field, such as
/// a joint without a body above it. A physics error names the id and the name of the entity.
pub fn export_scene(world: &World) -> Result<SceneDocument, SceneError> {
    validate_export_attachments(world)?;
    let view_layers = crate::view_layer_names(world);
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
            .unwrap_or_default()
            .to_file(view_layers)?,
        environment: crate::EnvironmentFile {
            lighting: world
                .get_resource::<Environment>()
                .copied()
                .unwrap_or_default(),
            screen_effects: world
                .get_resource::<crate::ScreenEffects>()
                .and_then(|effects| effects.scene.clone()),
            sky: match crate::Sky::file_of(world)? {
                crate::SkyFile::Gradient => None,
                file => Some(file),
            },
            sky_light_file: crate::Sky::light_file_of(world)?,
        },
        post_process: world
            .get_resource::<PostProcessSettings>()
            .copied()
            .unwrap_or_default(),
        entities: export_siblings(world, &ordered_roots(world), None, &BodiesAbove::default())?,
    })
}
