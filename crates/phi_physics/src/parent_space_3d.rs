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
    signs: Vec3,
}

impl ParentSpace3D {
    /// A transform chain with a singular parent cannot map a physics pose back to local space.
    pub fn read(world: &World, entity: Entity) -> Result<Option<Self>, SingularParentTransform3D> {
        let Some((parent, global)) = invertible_parent_transform_3d(world, entity)? else {
            return Ok(None);
        };
        let mut frames: Vec<_> = std::iter::once(parent)
            .chain(ancestors(world, parent))
            .map_while(|entity| world.get_component::<Transform3D>(entity))
            .map(|local| (local.rotation, scale_signs(local.scale)))
            .collect();
        frames.reverse();
        let (rotation, signs) = frames
            .into_iter()
            .reduce(|(rotation, signs), (local_rotation, local_signs)| {
                (
                    rotation * mirrored_rotation(signs, local_rotation),
                    signs * local_signs,
                )
            })
            .expect("the parent has a 3D transform");
        if !rotation.is_finite() {
            return Err(SingularParentTransform3D { parent });
        }
        Ok(Some(Self {
            entity: parent,
            global,
            rotation: rotation.normalize(),
            signs,
        }))
    }

    pub fn to_world(self, local: Transform3D) -> Transform3D {
        let affine = self.global.0 * GlobalTransform3D::from(local).0;
        Transform3D {
            position: affine.translation.into(),
            rotation: self.world_rotation(local.rotation),
            scale: signed_scale(
                GlobalTransform3D(affine),
                self.signs * scale_signs(local.scale),
            ),
        }
    }

    pub fn world_position(self, position: Vec3) -> Vec3 {
        self.global.0.transform_point3(position)
    }

    pub fn world_rotation(self, rotation: Quat) -> Quat {
        (self.rotation * mirrored_rotation(self.signs, rotation)).normalize()
    }

    pub fn local_position(self, position: Vec3) -> Vec3 {
        self.global.0.inverse().transform_point3(position)
    }

    pub fn local_rotation(self, rotation: Quat) -> Quat {
        mirrored_rotation(self.signs, self.rotation.inverse() * rotation).normalize()
    }
}

/// A matrix shows only if the number of its mirrors is odd, not on which axes they are. So the
/// signs come from the transform chain, as in Avian (MIT), and the matrix gives the lengths.
pub(crate) fn signed_scale(global: GlobalTransform3D, signs: Vec3) -> Vec3 {
    let matrix = global.0.matrix3;
    let lengths = Vec3::new(
        matrix.x_axis.length(),
        matrix.y_axis.length(),
        matrix.z_axis.length(),
    );
    lengths * signs
}

/// The rotation that has the same effect outside a mirror as `rotation` has below it, which is
/// `M R M` for the mirror matrix `M`. The function is its own inverse. Signs of plus one keep
/// each bit of the rotation.
pub(crate) fn mirrored_rotation(signs: Vec3, rotation: Quat) -> Quat {
    let axis = rotation.xyz() * signs * signs.element_product();
    Quat::from_xyzw(axis.x, axis.y, axis.z, rotation.w)
}

/// A zero of either sign is no mirror. `Vec3::signum` gives -1 for a negative zero.
pub(crate) fn scale_signs(scale: Vec3) -> Vec3 {
    Vec3::select(scale.cmplt(Vec3::ZERO), Vec3::NEG_ONE, Vec3::ONE)
}
