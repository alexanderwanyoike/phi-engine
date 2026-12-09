use phi_core::{Entity, Quat, Transform3D, Vec3, World};

use crate::{Body, BodyKind, CharacterBody, ChildOf, Collider2D, Collider3D};

/// Marks an explicit teleport until physics consumes the new pose.
#[derive(Debug, Clone, Copy)]
pub struct PhysicsTeleport3D;

/// Render-only pose history follows Godot physics interpolation (MIT). The world stays authoritative.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InterpolatedPose3D {
    pub previous_position: Vec3,
    pub previous_rotation: Quat,
    pub current_position: Vec3,
    pub current_rotation: Quat,
}

impl InterpolatedPose3D {
    pub fn new(transform: Transform3D) -> Self {
        Self {
            previous_position: transform.position,
            previous_rotation: transform.rotation,
            current_position: transform.position,
            current_rotation: transform.rotation,
        }
    }

    pub fn advance(&mut self, transform: Transform3D, enabled: bool) {
        if enabled {
            self.previous_position = self.current_position;
            self.previous_rotation = self.current_rotation;
            self.current_position = transform.position;
            self.current_rotation = transform.rotation;
        } else {
            *self = Self::new(transform);
        }
    }

    pub fn transform(self, fraction: f32, scale: Vec3) -> Transform3D {
        Transform3D {
            position: Vec3::new(
                blend(self.previous_position.x, self.current_position.x, fraction),
                blend(self.previous_position.y, self.current_position.y, fraction),
                blend(self.previous_position.z, self.current_position.z, fraction),
            ),
            rotation: self
                .previous_rotation
                .slerp(self.current_rotation, fraction),
            scale,
        }
    }
}

fn blend(previous: f32, current: f32, fraction: f32) -> f32 {
    if previous == current {
        current
    } else {
        previous * (1.0 - fraction) + current * fraction
    }
}

/// Root 3D physics bodies, including ones that scripts can change to a moving kind.
pub fn has_root_body_3d(world: &World, entity: Entity) -> bool {
    world.get_component::<ChildOf>(entity).is_none() && has_body_3d(world, entity)
}

fn has_body_3d(world: &World, entity: Entity) -> bool {
    world.get_component::<Collider2D>(entity).is_none()
        && (world.get_component::<Transform3D>(entity).is_some()
            || world.get_component::<Collider3D>(entity).is_some())
        && (world.get_component::<Body>(entity).is_some()
            || world.get_component::<CharacterBody>(entity).is_some())
}

/// The root bodies that the current 3D physics plugin can interpolate.
pub fn has_interpolated_body_3d(world: &World, entity: Entity) -> bool {
    world.get_component::<ChildOf>(entity).is_none()
        && can_render_interpolated_body_3d(world, entity)
}

pub(crate) fn can_render_interpolated_body_3d(world: &World, entity: Entity) -> bool {
    has_body_3d(world, entity)
        && (world
            .get_component::<Body>(entity)
            .is_some_and(|body| body.kind != BodyKind::Static)
            || world.get_component::<CharacterBody>(entity).is_some())
}

pub(crate) fn reset_interpolation(world: &mut World, entity: Entity) -> bool {
    if !has_interpolated_body_3d(world, entity) {
        return false;
    }
    let transform = world
        .get_component::<Transform3D>(entity)
        .copied()
        .unwrap_or_default();
    world.insert_component(entity, InterpolatedPose3D::new(transform));
    world.insert_component(entity, PhysicsTeleport3D);
    true
}

#[cfg(test)]
mod tests {
    use super::InterpolatedPose3D;
    use phi_core::{Quat, Transform3D, Vec3};

    #[test]
    fn a_constant_axis_keeps_its_exact_bits_during_a_blend() {
        let mut pose = InterpolatedPose3D::new(Transform3D::from_xyz(0.01, 0.01, 0.0));
        pose.advance(Transform3D::from_xyz(0.01, 0.02, 0.0), true);
        assert_eq!(
            pose.transform(0.2, Vec3::ONE).position.x.to_bits(),
            0.01_f32.to_bits()
        );
    }

    #[test]
    fn the_render_rotation_uses_spherical_interpolation_and_keeps_scale() {
        let mut pose = InterpolatedPose3D::new(Transform3D::default());
        pose.advance(
            Transform3D {
                position: Vec3::new(2.0, 4.0, 6.0),
                rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                ..Default::default()
            },
            true,
        );
        let transform = pose.transform(0.5, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(transform.position, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(transform.scale, Vec3::new(1.0, 2.0, 3.0));
        let expected = Quat::from_rotation_y(std::f32::consts::FRAC_PI_4);
        assert!(transform.rotation.abs_diff_eq(expected, 1e-6));
    }
}
