use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{apply_scene_command, ComponentFile, SceneCommand, SetComponentsArgs};

use crate::command_error::CommandError;
use crate::script_rotation::{script_rotation, RotationError};
use crate::wire_render_data::WireRenderData;
use crate::wire_transforms::{WireTransform2D, WireTransform3D};

/// All the entity data of one script spawn or sync.
#[derive(Default)]
pub(crate) struct EntityWrite {
    pub(crate) name_and_tag: Vec<ComponentFile>,
    pub(crate) transform2d: Option<WireTransform2D>,
    pub(crate) transform3d: Option<WireTransform3D>,
    pub(crate) render: WireRenderData,
}

impl EntityWrite {
    /// Sends one `SetComponents`, so a refused component writes none. A refused rotation is not
    /// a refused write: the entity keeps its old rotation, and the error comes back as `Ok`.
    pub(crate) fn apply(
        self,
        world: &mut World,
        entity: Entity,
        script_id: i64,
    ) -> Result<Option<RotationError>, CommandError> {
        let mut components = self.name_and_tag;
        components.extend(self.render.into_components(entity, self.transform2d)?);
        let rotation = self.transform3d.and_then(|t| {
            let (transform, rotation) = script_transform3d(world, entity, script_id, t);
            components.push(ComponentFile::Transform3D(transform));
            rotation.err()
        });
        let command = SceneCommand::SetComponents(SetComponentsArgs {
            id: entity.to_u64(),
            components,
        });
        apply_scene_command(world, command)?;
        Ok(rotation)
    }
}

fn script_transform3d(
    world: &World,
    entity: Entity,
    script_id: i64,
    t: WireTransform3D,
) -> (Transform3D, Result<Quat, RotationError>) {
    let old_rotation = world
        .get_component::<Transform3D>(entity)
        .map_or(Quat::IDENTITY, |old| old.rotation);
    // Keep the exact simulated quaternion when another component changed.
    let rotation = if Quat::from_array(t.rotation) == old_rotation {
        Ok(old_rotation)
    } else {
        script_rotation(script_id, t.rotation)
    };
    let transform = Transform3D {
        position: Vec3::new(t.x, t.y, t.z),
        rotation: rotation.as_ref().copied().unwrap_or(old_rotation),
        scale: Vec3::new(t.scale_x, t.scale_y, t.scale_z),
    };
    (transform, rotation)
}
