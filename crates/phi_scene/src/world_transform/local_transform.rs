use glam::{Affine2, Affine3A, Mat2, Mat3A, Vec2, Vec3};
use phi_core::{Entity, Transform2D, Transform3D, World};

use crate::physics::{can_render_interpolated_body_2d, can_render_interpolated_body_3d};
use crate::{InterpolatedPose2D, InterpolatedPose3D, PhysicsInterpolationEnabled, RenderPose3D};

use super::{GlobalTransform2D, GlobalTransform3D};

/// A local transform kind and its world transform, so that one walk serves 2D and 3D.
pub(super) trait LocalTransform: Copy + 'static {
    type Global: Copy + From<Self> + 'static;
    /// The sign of the scale on each axis, 1 or -1.
    type Signs: Copy;

    /// The world transform of an entity with this local transform under `parent`.
    fn under(self, parent: &Self::Global) -> Self::Global;

    /// The render local transform, which can lag behind the authoritative simulation pose.
    fn for_render(self, world: &World, entity: Entity, fraction: f32) -> Self;

    /// The local transform that gives the world transform `global` under `parent`, or under no
    /// parent, with the scale signs `signs`. This is Bevy's `GlobalTransform::reparented_to`.
    /// `None` when `global` or `parent` has a scale of zero, or a scale so small that the matrix
    /// cannot be inverted. The glam decomposition gives a mirror only on x, so the signs go out
    /// of the axes before it, and back on the lengths after it.
    fn local_for(
        global: &Self::Global,
        parent: Option<&Self::Global>,
        signs: Self::Signs,
    ) -> Option<Self>;

    /// The signs that glam gives: the x axis has the sign of the determinant.
    fn determinant_signs(global: &Self::Global, parent: Option<&Self::Global>) -> Self::Signs;
}

impl LocalTransform for Transform3D {
    type Global = GlobalTransform3D;
    type Signs = Vec3;

    fn under(self, parent: &GlobalTransform3D) -> GlobalTransform3D {
        GlobalTransform3D(parent.0 * GlobalTransform3D::from(self).0)
    }

    fn for_render(self, world: &World, entity: Entity, fraction: f32) -> Self {
        if !interpolation_enabled(world) {
            return self;
        }
        if let Some(pose) = world.get_component::<RenderPose3D>(entity) {
            return pose.0;
        }
        world
            .get_component::<InterpolatedPose3D>(entity)
            .filter(|_| can_render_interpolated_body_3d(world, entity))
            .map_or(self, |pose| pose.transform(fraction, self.scale))
    }

    fn local_for(
        global: &GlobalTransform3D,
        parent: Option<&GlobalTransform3D>,
        signs: Vec3,
    ) -> Option<Self> {
        let relative = match parent {
            Some(parent) if invertible(parent.0.matrix3.determinant()) => {
                parent.0.inverse() * global.0
            }
            Some(_) => return None,
            None => global.0,
        };
        if !invertible(relative.matrix3.determinant()) {
            return None;
        }
        let axes = relative.matrix3;
        let unmirrored = Affine3A {
            matrix3: Mat3A::from_cols(
                axes.x_axis * signs.x,
                axes.y_axis * signs.y,
                axes.z_axis * signs.z,
            ),
            translation: relative.translation,
        };
        let (lengths, rotation, position) = unmirrored.to_scale_rotation_translation();
        // Under a shear the axes are not at right angles, so their quaternion is not unit length.
        Some(Self {
            position,
            rotation: rotation.normalize(),
            scale: lengths * signs,
        })
    }

    fn determinant_signs(global: &GlobalTransform3D, parent: Option<&GlobalTransform3D>) -> Vec3 {
        let parent = parent.map_or(1.0, |parent| parent.0.matrix3.determinant().signum());
        Vec3::new(global.0.matrix3.determinant().signum() * parent, 1.0, 1.0)
    }
}

impl LocalTransform for Transform2D {
    type Global = GlobalTransform2D;
    type Signs = Vec2;

    fn under(self, parent: &GlobalTransform2D) -> GlobalTransform2D {
        let local = GlobalTransform2D::from(self);
        GlobalTransform2D {
            affine: parent.affine * local.affine,
            z: parent.z + local.z,
        }
    }

    fn for_render(self, world: &World, entity: Entity, fraction: f32) -> Self {
        if !interpolation_enabled(world) {
            return self;
        }
        world
            .get_component::<InterpolatedPose2D>(entity)
            .filter(|_| can_render_interpolated_body_2d(world, entity))
            .map_or(self, |pose| pose.transform(fraction, self))
    }

    fn local_for(
        global: &GlobalTransform2D,
        parent: Option<&GlobalTransform2D>,
        signs: Vec2,
    ) -> Option<Self> {
        let relative = match parent {
            Some(parent) if invertible(parent.affine.matrix2.determinant()) => {
                parent.affine.inverse() * global.affine
            }
            Some(_) => return None,
            None => global.affine,
        };
        if !invertible(relative.matrix2.determinant()) {
            return None;
        }
        let axes = relative.matrix2;
        let unmirrored = Affine2::from_mat2_translation(
            Mat2::from_cols(axes.x_axis * signs.x, axes.y_axis * signs.y),
            relative.translation,
        );
        let (lengths, rotation, position) = unmirrored.to_scale_angle_translation();
        Some(Self {
            position,
            rotation,
            scale: lengths * signs,
            z: parent.map_or(global.z, |parent| global.z - parent.z),
        })
    }

    fn determinant_signs(global: &GlobalTransform2D, parent: Option<&GlobalTransform2D>) -> Vec2 {
        let parent = parent.map_or(1.0, |parent| parent.affine.matrix2.determinant().signum());
        Vec2::new(global.affine.matrix2.determinant().signum() * parent, 1.0)
    }
}

fn interpolation_enabled(world: &World) -> bool {
    world
        .get_resource::<PhysicsInterpolationEnabled>()
        .copied()
        .unwrap_or_default()
        .0
}

pub(super) fn invertible(determinant: f32) -> bool {
    determinant.is_finite() && determinant != 0.0
}
