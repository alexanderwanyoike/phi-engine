//! Tests that fixed cases give the stated `f32` bits on the desktop. Card 13 of the scene
//! hierarchy HLDD adds a browser test with the same bits, so that the desktop and the browser
//! agree.

use glam::Vec3;
use phi_core::{Quat, Transform2D, Transform3D, World};
use phi_scene::{
    propagate_transforms, set_parent, GlobalTransform2D, GlobalTransform3D, KeepTransform,
};

// The rotations come as bits, not from angles, so that these tests check only the arithmetic.
// The test of sin and cos below checks the angles.

fn quat_from_bits(bits: [u32; 4]) -> Quat {
    Quat::from_array(bits.map(f32::from_bits))
}

/// The YXZ angles (0.7, 0.3, -0.2) as a quaternion.
fn parent_rotation() -> Quat {
    quat_from_bits([0x3dd8_bca2, 0x3eb3_e682, 0xbe13_29b2, 0x3f6b_4816])
}

/// The YXZ angles (-0.4, 1.1, 0.25) as a quaternion.
fn child_rotation() -> Quat {
    quat_from_bits([0x3ef9_6c69, 0xbe6d_7b5d, 0x3e54_2c94, 0x3f50_e9a7])
}

#[test]
fn a_rotated_parent_and_child_give_the_stated_world_transform_bits() {
    let mut world = World::new();
    let parent = world.spawn();
    world.insert_component(
        parent,
        Transform3D::from_xyz(1.0, 2.0, 3.0)
            .with_rotation(parent_rotation())
            .with_scale(Vec3::new(2.0, 1.0, 0.5)),
    );
    let child = world.spawn();
    world.insert_component(
        child,
        Transform3D::from_xyz(0.5, -1.0, 2.0)
            .with_rotation(child_rotation())
            .with_scale(Vec3::new(1.0, 3.0, 1.0)),
    );
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();

    propagate_transforms(&mut world);

    let global = world.get_component::<GlobalTransform3D>(child).unwrap();
    assert_eq!(
        global.0.to_cols_array().map(f32::to_bits),
        [
            0x3fae_b0f7,
            0xbe92_de64,
            0xbf5e_4ed5,
            0xbfa8_a6bc,
            0x3fc8_9590,
            0x404b_6d09,
            0xbed9_6490,
            0xbf54_40cb,
            0x3e9d_cb46,
            0x3ffe_8d2c,
            0x3f14_1164,
            0x403d_7ed6,
        ]
    );
}

/// The SSE2 code of glam adds the terms of a quaternion product in another order than the
/// scalar code that WebAssembly runs, so this product has other bits without `scalar-math`.
#[test]
fn the_parent_rotation_times_the_child_rotation_gives_the_bits_of_the_scalar_code() {
    let product = parent_rotation() * child_rotation();

    assert_eq!(
        product.to_array().map(f32::to_bits),
        [0x3f12_d542, 0xbc96_4aa0, 0xbdfb_0197, 0x3f4f_4a81]
    );
}

/// The platform library of the desktop and the `libm` crate that WebAssembly uses give other
/// bits of `sin` and `cos` for these angles.
#[test]
fn a_rotated_2d_entity_gives_the_libm_bits_of_sin_and_cos() {
    // Each case: the angle, then the bits of its sin and cos from libm 0.2.16.
    let cases = [
        (-9.99757_f32, 0x3f0a_bf3e_u32, 0xbf57_23dd_u32),
        (-8.639355, 0xbf35_061d, 0xbf35_03ca),
    ];
    let mut world = World::new();
    let entities = cases.map(|(angle, _, _)| {
        let entity = world.spawn();
        world.insert_component(entity, Transform2D::default().with_rotation(angle));
        entity
    });

    propagate_transforms(&mut world);

    for (entity, (_, sin, cos)) in entities.into_iter().zip(cases) {
        let global = world.get_component::<GlobalTransform2D>(entity).unwrap();
        assert_eq!(
            global.affine.matrix2.to_cols_array().map(f32::to_bits),
            [cos, sin, sin ^ 0x8000_0000, cos]
        );
    }
}

#[test]
fn blended_2d_turns_use_the_libm_world_transform_math() {
    use phi_scene::InterpolatedPose2D;

    let current = Transform2D::default().with_rotation(-13.549026);
    let mut pose = InterpolatedPose2D::new(Transform2D::default());
    pose.advance(current, true);

    assert_eq!(
        pose.transform(0.375, current).rotation.to_bits(),
        0xbebcab74
    );
}
