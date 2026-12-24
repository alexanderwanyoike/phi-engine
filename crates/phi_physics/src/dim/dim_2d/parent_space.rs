use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{
    ancestors, invertible_parent_transform_2d, GlobalTransform2D, SingularParentTransform2D,
};

/// The immediate parent space used by physics. It comes from the current entity tree,
/// not from the render pass. The inverse writeback follows Avian's physics transform sync (MIT).
#[derive(Clone, Copy)]
pub(crate) struct ParentSpace {
    pub entity: Entity,
    global: GlobalTransform2D,
    rotation: f32,
    signs: Vec2,
}

impl ParentSpace {
    /// A transform chain with a singular parent cannot map a physics pose back to local space.
    pub fn read(world: &World, entity: Entity) -> Result<Option<Self>, SingularParentTransform2D> {
        let Some((parent, global)) = invertible_parent_transform_2d(world, entity)? else {
            return Ok(None);
        };
        let chain: Vec<_> = std::iter::once(parent)
            .chain(ancestors(world, parent))
            .map_while(|entity| world.get_component::<Transform2D>(entity))
            .collect();
        // The matrix has the angle only from -pi to pi, so the sum comes from the chain.
        let (rotation, signs) =
            chain
                .into_iter()
                .rev()
                .fold((0.0, Vec2::ONE), |(rotation, signs), local| {
                    (
                        rotation + mirrored_angle(signs, local.rotation),
                        signs * scale_signs(local.scale),
                    )
                });
        if !rotation.is_finite() {
            return Err(SingularParentTransform2D { parent });
        }
        Ok(Some(Self {
            entity: parent,
            global,
            rotation,
            signs,
        }))
    }

    pub fn world_position(self, position: Vec2) -> Vec2 {
        self.global.affine.transform_point2(position)
    }

    pub fn world_rotation(self, rotation: f32) -> f32 {
        self.rotation + mirrored_angle(self.signs, rotation)
    }

    pub fn local_position(self, position: Vec2) -> Vec2 {
        self.global.affine.inverse().transform_point2(position)
    }

    pub fn local_rotation(self, rotation: f32) -> f32 {
        mirrored_angle(self.signs, rotation - self.rotation)
    }
}

/// A matrix shows only if the number of its mirrors is odd, not on which axes they are. So the
/// signs come from the transform chain, as in Avian (MIT), and the matrix gives the lengths.
pub(crate) fn signed_scale(global: GlobalTransform2D, signs: Vec2) -> Vec2 {
    let matrix = global.affine.matrix2;
    Vec2::new(matrix.x_axis.length(), matrix.y_axis.length()) * signs
}

/// A mirror on one axis turns an angle below it to the other side. Mirrors on both axes are a half
/// turn, which keeps the side. The function is its own inverse.
pub(crate) fn mirrored_angle(signs: Vec2, angle: f32) -> f32 {
    signs.x * signs.y * angle
}

/// A zero of either sign is no mirror. `Vec2::signum` gives -1 for a negative zero.
pub(crate) fn scale_signs(scale: Vec2) -> Vec2 {
    Vec2::select(scale.cmplt(Vec2::ZERO), Vec2::NEG_ONE, Vec2::ONE)
}
