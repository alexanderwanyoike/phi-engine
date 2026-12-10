use glam::Mat3;
use phi_core::{normalized_rotation, Entity, Quat, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_scene::{GlobalTransform2D, GlobalTransform3D};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WireTransform2D {
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub z: f32,
}

impl From<&Transform2D> for WireTransform2D {
    fn from(value: &Transform2D) -> Self {
        Self {
            x: value.position.x,
            y: value.position.y,
            rotation: value.rotation,
            scale_x: value.scale.x,
            scale_y: value.scale.y,
            z: value.z,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WireTransform3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rotation: [f32; 4],
    pub scale_x: f32,
    pub scale_y: f32,
    pub scale_z: f32,
}

impl From<&Transform3D> for WireTransform3D {
    fn from(value: &Transform3D) -> Self {
        Self {
            x: value.position.x,
            y: value.position.y,
            z: value.position.z,
            rotation: value.rotation.to_array(),
            scale_x: value.scale.x,
            scale_y: value.scale.y,
            scale_z: value.scale.z,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub(crate) struct WireTransforms {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) transform2d: Option<WireTransform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) transform3d: Option<WireTransform3D>,
}

impl WireTransforms {
    pub(crate) fn world(world: &World, entity: Entity) -> Self {
        Self {
            // A removed local transform can leave a global component in the world.
            transform2d: world
                .get_component::<Transform2D>(entity)
                .and_then(|_| read_world_2d(world.get_component::<GlobalTransform2D>(entity)?)),
            transform3d: world
                .get_component::<Transform3D>(entity)
                .and_then(|_| read_world_3d(world.get_component::<GlobalTransform3D>(entity)?)),
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct TransformUpdate {
    pub(crate) id: i64,
    #[serde(flatten)]
    pub(crate) transforms: WireTransforms,
    #[serde(skip_serializing_if = "Option::is_none")]
    use_local: Option<bool>,
}

impl TransformUpdate {
    pub(crate) fn snapshot(id: i64, transforms: WireTransforms) -> Self {
        Self {
            id,
            transforms,
            use_local: None,
        }
    }

    pub(crate) fn use_local(id: i64, transforms: WireTransforms) -> Self {
        Self {
            id,
            transforms,
            use_local: Some(true),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn is_use_local(&self) -> bool {
        self.use_local == Some(true)
    }
}

fn read_world_2d(global: &GlobalTransform2D) -> Option<WireTransform2D> {
    let affine = global.affine;
    if !affine.is_finite() || !global.z.is_finite() {
        return None;
    }
    let x = affine.matrix2.x_axis;
    let y = affine.matrix2.y_axis;
    let scale = Vec2::new(x.length(), y.length());
    let determinant = affine.matrix2.determinant();
    let (scale, rotation, position) = if determinant.is_finite()
        && determinant != 0.0
        && scale.is_finite()
        && scale.cmpgt(Vec2::ZERO).all()
    {
        affine.to_scale_angle_translation()
    } else {
        let (right, width) = unit_axis_2d(x);
        let (up, height) = unit_axis_2d(y);
        let width = if right.perp_dot(up) < 0.0 {
            -width
        } else {
            width
        };
        let rotation = if up != Vec2::ZERO {
            Vec2::new(up.y, -up.x).to_angle()
        } else {
            right.to_angle()
        };
        (Vec2::new(width, height), rotation, affine.translation)
    };
    if !scale.is_finite() {
        return None;
    }
    Some(WireTransform2D::from(&Transform2D {
        position,
        rotation,
        scale,
        z: global.z,
    }))
}

fn read_world_3d(global: &GlobalTransform3D) -> Option<WireTransform3D> {
    let affine = global.0;
    if !affine.is_finite() {
        return None;
    }
    let basis = affine.matrix3;
    let scale = Vec3::new(
        basis.x_axis.length(),
        basis.y_axis.length(),
        basis.z_axis.length(),
    );
    let determinant = basis.determinant();
    let (scale, rotation, position) = if determinant.is_finite()
        && determinant != 0.0
        && scale.is_finite()
        && scale.cmpgt(Vec3::ZERO).all()
    {
        affine.to_scale_rotation_translation()
    } else {
        let (mut right, mut width) = unit_axis_3d(basis.x_axis.into());
        let (up, height) = unit_axis_3d(basis.y_axis.into());
        let (forward, depth) = unit_axis_3d(basis.z_axis.into());
        let orientation = right.dot(up.cross(forward));
        if orientation < 0.0 {
            right = -right;
            width = -width;
        }
        let rotation = if orientation == 0.0 {
            collapsed_rotation(right, up, forward)
        } else {
            Quat::from_mat3(&Mat3::from_cols(right, up, forward))
        };
        (
            Vec3::new(width, height, depth),
            rotation,
            affine.translation.into(),
        )
    };
    if !scale.is_finite() {
        return None;
    }
    let rotation = if rotation.is_normalized() {
        rotation
    } else {
        normalized_rotation(rotation)?
    };
    Some(WireTransform3D::from(&Transform3D {
        position,
        rotation,
        scale,
    }))
}

fn collapsed_rotation(right: Vec3, up: Vec3, forward: Vec3) -> Quat {
    // Use two independent axes and a cross product to recover a right-handed basis.
    for (first, second, index) in [(right, up, 0), (up, forward, 1), (forward, right, 2)] {
        let (normal, _) = unit_axis_3d(first.cross(second));
        if normal == Vec3::ZERO {
            continue;
        }
        let tangent = normal.cross(first);
        let mut axes = [Vec3::ZERO; 3];
        axes[index] = first;
        axes[(index + 1) % 3] = tangent;
        axes[(index + 2) % 3] = normal;
        let [right, up, forward] = axes;
        return Quat::from_mat3(&Mat3::from_cols(right, up, forward));
    }
    for (axis, direction) in [(Vec3::X, right), (Vec3::Y, up), (Vec3::Z, forward)] {
        if direction != Vec3::ZERO {
            return Quat::from_rotation_arc(axis, direction);
        }
    }
    Quat::IDENTITY
}

fn unit_axis_2d(axis: Vec2) -> (Vec2, f32) {
    let largest = axis.abs().max_element();
    if largest == 0.0 {
        return (Vec2::ZERO, 0.0);
    }
    // Scale before squaring to keep small and large finite axes in range.
    let axis = axis / Vec2::splat(largest);
    let length = axis.length();
    (axis / length, largest * length)
}

fn unit_axis_3d(axis: Vec3) -> (Vec3, f32) {
    let largest = axis.abs().max_element();
    if largest == 0.0 {
        return (Vec3::ZERO, 0.0);
    }
    let axis = axis / Vec3::splat(largest);
    let length = axis.length();
    (axis / length, largest * length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_snapshot_keeps_the_direction_of_a_lone_axis() {
        let turned = Quat::from_rotation_z(0.5) * Quat::from_rotation_x(0.8);
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            let local = Transform3D::default()
                .with_rotation(turned)
                .with_scale(axis);
            let world = read_world_3d(&local.into()).unwrap();
            assert!((Quat::from_array(world.rotation) * axis).abs_diff_eq(turned * axis, 0.00001));
        }
    }

    #[test]
    fn a_world_snapshot_keeps_a_turn_when_one_scale_axis_is_zero() {
        let turned = Quat::from_rotation_z(0.5);
        for scale in [
            Vec3::new(0.0, 2.0, 3.0),
            Vec3::new(1.0, 0.0, 3.0),
            Vec3::new(1.0, 2.0, 0.0),
        ] {
            let local = Transform3D::default()
                .with_rotation(turned)
                .with_scale(scale);
            let world = read_world_3d(&local.into()).unwrap();
            assert!(Quat::from_array(world.rotation).dot(turned).abs() > 0.99999);
        }
    }

    #[test]
    fn a_world_snapshot_keeps_a_turn_at_large_and_small_finite_scales() {
        for scale in [1e-30, 1e30] {
            let local2d = Transform2D::default()
                .with_rotation(0.5)
                .with_scale(scale, scale);
            let world2d = read_world_2d(&local2d.into()).expect("the 2D transform is finite");
            assert!((world2d.scale_x / scale - 1.0).abs() < 0.00001);
            assert!((world2d.rotation - local2d.rotation).abs() < 0.00001);

            let turned = Quat::from_rotation_z(0.5);
            let local3d = Transform3D::default()
                .with_rotation(turned)
                .with_uniform_scale(scale);
            let world3d = read_world_3d(&local3d.into()).expect("the 3D transform is finite");
            assert!((world3d.scale_x / scale - 1.0).abs() < 0.00001);
            assert!(Quat::from_array(world3d.rotation).dot(turned).abs() > 0.99999);
        }
    }
}
