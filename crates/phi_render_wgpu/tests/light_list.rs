//! The light list of each mesh, with no GPU.

use phi_core::{Color, Mat4, Quat, Vec3};
use phi_render::{MeshInstanceDesc, PointLightDesc};
use phi_render_wgpu::{LightList, MAX_FRAME_POINT_LIGHTS};
use phi_scene::{Material3D, MeshShape3D};

fn cube(position: Vec3, scale: Vec3, rotation: Quat) -> MeshInstanceDesc {
    MeshInstanceDesc {
        shape: MeshShape3D::Cube,
        transform: Mat4::from_scale_rotation_translation(scale, rotation, position),
        material: Material3D::default(),
    }
}

fn small_cube(position: Vec3) -> MeshInstanceDesc {
    cube(position, Vec3::ONE, Quat::IDENTITY)
}

fn light(position: Vec3, intensity: f32, radius: f32) -> PointLightDesc {
    PointLightDesc {
        position,
        color: Color::rgb(1.0, 0.8, 0.6),
        intensity,
        radius,
    }
}

fn lists(meshes: &[MeshInstanceDesc], lights: &[PointLightDesc]) -> Vec<Vec<u8>> {
    LightList::for_each_mesh(meshes, lights)
        .iter()
        .map(|list| list.indices().to_vec())
        .collect()
}

#[test]
fn a_mesh_far_from_a_light_does_not_get_that_light() {
    let meshes = [
        small_cube(Vec3::new(1.0, 0.0, 0.0)),
        small_cube(Vec3::new(20.0, 0.0, 2.0)),
        small_cube(Vec3::new(10.0, 0.0, 0.0)),
    ];
    let lights = [
        light(Vec3::ZERO, 4.0, 3.0),
        light(Vec3::new(20.0, 0.0, 0.0), 4.0, 3.0),
    ];

    assert_eq!(lists(&meshes, &lights), vec![vec![0], vec![1], vec![]]);
}

#[test]
fn a_light_with_intensity_0_is_in_no_list() {
    let meshes = [small_cube(Vec3::ZERO), small_cube(Vec3::new(1.0, 0.0, 0.0))];
    let lights = [
        light(Vec3::ZERO, 0.0, 5.0),
        light(Vec3::ZERO, 2.0, 5.0),
        light(Vec3::ZERO, 0.0, 5.0),
    ];

    assert_eq!(lists(&meshes, &lights), vec![vec![1], vec![1]]);
}

#[test]
fn a_light_reaches_a_large_mesh_at_its_nearest_point() {
    let ground = cube(Vec3::ZERO, Vec3::new(40.0, 0.2, 40.0), Quat::IDENTITY);
    let lights = [
        light(Vec3::new(18.0, 1.0, 0.0), 4.0, 3.0),
        light(Vec3::new(25.0, 1.0, 0.0), 4.0, 3.0),
    ];

    assert_eq!(lists(&[ground], &lights), vec![vec![0]]);
}

#[test]
fn a_turned_mesh_gets_the_lights_along_its_turned_length() {
    let beam = cube(
        Vec3::ZERO,
        Vec3::new(10.0, 1.0, 1.0),
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
    );
    let lights = [
        light(Vec3::new(0.0, 0.0, 5.5), 4.0, 1.0),
        light(Vec3::new(5.5, 0.0, 0.0), 4.0, 1.0),
    ];

    assert_eq!(lists(&[beam], &lights), vec![vec![0]]);
}

#[test]
fn a_light_just_above_the_top_of_a_pyramid_reaches_it() {
    let pyramid = MeshInstanceDesc {
        shape: MeshShape3D::Pyramid,
        transform: Mat4::IDENTITY,
        material: Material3D::default(),
    };
    let lights = [light(Vec3::new(0.0, 1.0, 0.0), 4.0, 0.5)];

    assert_eq!(lists(&[pyramid], &lights), vec![vec![0]]);
}

#[test]
fn a_light_with_a_very_short_radius_reaches_as_far_as_the_shader_lights() {
    let lights = [light(Vec3::new(0.0, 0.9, 0.0), 4.0, 0.1)];

    assert_eq!(lists(&[small_cube(Vec3::ZERO)], &lights), vec![vec![0]]);
}

#[test]
fn a_mesh_gets_the_first_16_lights_that_reach_it() {
    let mut lights = vec![light(Vec3::new(50.0, 0.0, 0.0), 4.0, 3.0)];
    lights.extend((0..20).map(|_| light(Vec3::ZERO, 4.0, 3.0)));

    assert_eq!(
        lists(&[small_cube(Vec3::ZERO)], &lights),
        vec![(1..=16).collect::<Vec<u8>>()]
    );
}

#[test]
fn only_the_first_256_lights_of_the_frame_are_in_lists() {
    let mut lights: Vec<PointLightDesc> = (0..MAX_FRAME_POINT_LIGHTS)
        .map(|_| light(Vec3::new(50.0, 0.0, 0.0), 4.0, 3.0))
        .collect();
    lights.extend((0..4).map(|_| light(Vec3::ZERO, 4.0, 3.0)));

    assert_eq!(
        lists(&[small_cube(Vec3::ZERO)], &lights),
        vec![Vec::<u8>::new()]
    );
}
