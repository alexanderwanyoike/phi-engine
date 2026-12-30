//! The light list of each mesh, with no GPU.

use phi_core::{Color, Mat4, Quat, Vec3};
use phi_render::{LightList, MAX_FRAME_LIGHTS};
use phi_render::{MeshInstanceDesc, PointLightDesc};
use phi_scene::{LayerMask, Material3D, MeshShape3D};

fn cube(position: Vec3, scale: Vec3, rotation: Quat) -> MeshInstanceDesc {
    MeshInstanceDesc {
        entity: None,
        layer_bit: 1,
        mesh: phi_scene::MeshSource3D::Shape(MeshShape3D::Cube),
        transform: Mat4::from_scale_rotation_translation(scale, rotation, position),
        material: Material3D::default(),
        not_shadow_caster: false,
        not_shadow_receiver: false,
        skin: None,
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
        shadows: false,
        shadow_depth_bias: 0.08,
        shadow_normal_bias: 0.6,
        shadow_caster_mask: LayerMask::ALL,
    }
}

fn lists(meshes: &[MeshInstanceDesc], lights: &[PointLightDesc]) -> Vec<Vec<u8>> {
    let mut frame = phi_render::FrameDesc::extract(&phi_core::World::new());
    frame.meshes = meshes.to_vec();
    frame.point_lights = lights.to_vec();
    LightList::for_frame(&frame)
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
        entity: None,
        layer_bit: 1,
        mesh: phi_scene::MeshSource3D::Shape(MeshShape3D::Pyramid),
        transform: Mat4::IDENTITY,
        material: Material3D::default(),
        not_shadow_caster: false,
        not_shadow_receiver: false,
        skin: None,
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
    let mut lights: Vec<PointLightDesc> = (0..MAX_FRAME_LIGHTS)
        .map(|_| light(Vec3::new(50.0, 0.0, 0.0), 4.0, 3.0))
        .collect();
    lights.extend((0..4).map(|_| light(Vec3::ZERO, 4.0, 3.0)));

    assert_eq!(
        lists(&[small_cube(Vec3::ZERO)], &lights),
        vec![Vec::<u8>::new()]
    );
}

fn spot(position: Vec3) -> phi_render::SpotLightDesc {
    phi_render::SpotLightDesc {
        position,
        direction: Vec3::NEG_Y,
        color: Color::WHITE,
        intensity: 4.0,
        range: 3.0,
        cone: phi_render::SpotCone::new(0.25, 0.5),
        shadows: false,
        shadow_depth_bias: 0.02,
        shadow_normal_bias: 1.8,
        shadow_caster_mask: LayerMask::ALL,
    }
}

#[test]
fn point_and_spot_lights_share_the_mesh_limit_and_indices() {
    use phi_render::{FrameDesc, MAX_MESH_LIGHTS};
    let mut frame = FrameDesc::extract(&phi_core::World::new());
    frame.meshes.push(small_cube(Vec3::ZERO));
    frame.point_lights = vec![light(Vec3::ZERO, 4.0, 3.0); MAX_MESH_LIGHTS - 1];
    frame.spot_lights = vec![spot(Vec3::Y); 2];

    let lists = LightList::for_frame(&frame);
    assert_eq!(lists[0].indices(), (0..16).collect::<Vec<u8>>());
    assert!(frame.local_light(14).unwrap().spot.is_none());
    assert!(frame.local_light(15).unwrap().spot.is_some());
}

#[test]
fn a_spot_can_use_the_last_frame_index_but_not_the_next_one() {
    use phi_render::{FrameDesc, MAX_FRAME_LIGHTS};
    let mut frame = FrameDesc::extract(&phi_core::World::new());
    frame.meshes.push(small_cube(Vec3::ZERO));
    frame.point_lights = vec![light(Vec3::X * 50.0, 4.0, 3.0); MAX_FRAME_LIGHTS - 1];
    frame.spot_lights = vec![spot(Vec3::Y), spot(Vec3::Y)];

    assert_eq!(LightList::for_frame(&frame)[0].indices(), &[u8::MAX]);
    let selected = frame.local_light(usize::from(u8::MAX)).unwrap();
    assert_eq!(selected.position, Vec3::Y);
    assert!(selected.spot.is_some());
}

#[test]
fn spots_pointing_away_do_not_fill_the_mesh_light_list() {
    use phi_render::{FrameDesc, MAX_MESH_LIGHTS};
    let mut frame = FrameDesc::extract(&phi_core::World::new());
    frame.meshes.push(small_cube(Vec3::ZERO));
    let mut away = spot(Vec3::Y);
    away.direction = Vec3::Y;
    frame.spot_lights = vec![away; MAX_MESH_LIGHTS];
    frame.spot_lights.push(spot(Vec3::Y));

    assert_eq!(LightList::for_frame(&frame)[0].indices(), &[16]);
}

#[test]
fn a_spot_reaches_the_mesh_if_the_box_overlaps_the_cone() {
    use phi_render::FrameDesc;
    let mut frame = FrameDesc::extract(&phi_core::World::new());
    frame.meshes.push(small_cube(Vec3::new(0.7, 0.0, 0.0)));
    frame.meshes.push(small_cube(Vec3::new(2.0, 0.0, 0.0)));
    frame.spot_lights = vec![spot(Vec3::Y)];

    let lists = LightList::for_frame(&frame);
    assert_eq!(lists[0].indices(), &[0]);
    assert!(lists[1].indices().is_empty());
}

#[test]
fn a_spot_with_a_nan_range_is_not_in_any_light_list() {
    let mut frame = phi_render::FrameDesc::extract(&phi_core::World::new());
    frame.meshes.push(small_cube(Vec3::ZERO));
    let mut light = spot(Vec3::Y);
    light.range = f32::NAN;
    frame.spot_lights.push(light);
    assert!(LightList::for_frame(&frame)[0].indices().is_empty());
}
