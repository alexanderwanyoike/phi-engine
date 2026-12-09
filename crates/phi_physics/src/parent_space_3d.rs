use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    ancestors, invertible_parent_transform_3d, GlobalTransform3D, SingularParentTransform3D,
};

/// The immediate parent space used by physics. It comes from the current entity tree,
/// not from the render pass. The inverse writeback follows Avian's physics transform sync (MIT).
#[derive(Clone, Copy)]
pub(crate) struct ParentSpace3D {
    pub entity: Entity,
    global: GlobalTransform3D,
    rotation: Quat,
}

impl ParentSpace3D {
    /// A transform chain with a singular parent cannot map a physics pose back to local space.
    pub fn read(world: &World, entity: Entity) -> Result<Option<Self>, SingularParentTransform3D> {
        let Some((parent, global)) = invertible_parent_transform_3d(world, entity)? else {
            return Ok(None);
        };
        let mut rotations: Vec<_> = std::iter::once(parent)
            .chain(ancestors(world, parent))
            .map_while(|entity| world.get_component::<Transform3D>(entity))
            .map(|local| local.rotation)
            .collect();
        rotations.reverse();
        let rotation = rotations
            .into_iter()
            .reduce(|outer, local| outer * local)
            .expect("the parent has a 3D transform");
        if !rotation.is_finite() {
            return Err(SingularParentTransform3D { parent });
        }
        Ok(Some(Self {
            entity: parent,
            global,
            rotation: rotation.normalize(),
        }))
    }

    pub fn to_world(self, local: Transform3D) -> Transform3D {
        let affine = self.global.0 * GlobalTransform3D::from(local).0;
        Transform3D {
            position: affine.translation.into(),
            rotation: self.world_rotation(local.rotation),
            scale: signed_scale(GlobalTransform3D(affine)),
        }
    }

    pub fn world_position(self, position: Vec3) -> Vec3 {
        self.global.0.transform_point3(position)
    }

    pub fn world_rotation(self, rotation: Quat) -> Quat {
        (self.rotation * rotation).normalize()
    }

    pub fn local_position(self, position: Vec3) -> Vec3 {
        self.global.0.inverse().transform_point3(position)
    }

    pub fn local_rotation(self, rotation: Quat) -> Quat {
        (self.rotation.inverse() * rotation).normalize()
    }
}

pub(crate) fn signed_scale(global: GlobalTransform3D) -> Vec3 {
    let matrix = global.0.matrix3;
    let mut scale = Vec3::new(
        matrix.x_axis.length(),
        matrix.y_axis.length(),
        matrix.z_axis.length(),
    );
    if matrix.determinant() < 0.0 {
        scale.x = -scale.x;
    }
    scale
}
