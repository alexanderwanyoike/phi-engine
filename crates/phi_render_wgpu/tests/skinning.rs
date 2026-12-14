use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{AmbientOcclusion, FrameDesc, RenderLevel, ShadowQuality};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, ModelInstance,
};

#[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
#[path = "skinning/game_vertex.rs"]
mod game_vertex;
#[path = "../../phi_scene/tests/gltf_fixture/posed_strip.rs"]
mod posed_strip;

const WIDTH: u32 = 240;
const HEIGHT: u32 = 180;

fn different_pixels(a: &[u8], b: &[u8], tolerance: u8) -> usize {
    a.chunks_exact(4)
        .zip(b.chunks_exact(4))
        .filter(|(a, b)| {
            a.iter()
                .zip(b.iter())
                .any(|(&a, &b)| a.abs_diff(b) > tolerance)
        })
        .count()
}

fn foreground(pixel: &[u8]) -> bool {
    pixel[1] > 128 && pixel[1].saturating_sub(pixel[0]) > 40
}

fn pose_matches_reference(level: RenderLevel) {
    let start = std::time::Instant::now();
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    eprintln!(
        "{level:?} warm-up on {}: {:?}",
        renderer.caps().adapter,
        start.elapsed()
    );
    assert_eq!(
        renderer.caps().level,
        level,
        "the test requires an adapter for {level:?}"
    );
    let posed = FrameDesc::extract(&posed_strip::strip_world(false));
    let reference = FrameDesc::extract(&posed_strip::strip_world(true));
    let expected = renderer.render_to_rgba8(&reference, None).unwrap();
    let actual = renderer.render_to_rgba8(&posed, None).unwrap();
    assert!(
        expected
            .chunks_exact(4)
            .filter(|pixel| foreground(pixel))
            .count()
            > 1000
    );
    let different = different_pixels(&expected, &actual, 6);
    assert!(
        different <= 32,
        "{level:?} pose differs from the rigid reference at {different} pixels"
    );

    let mut basic = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    basic.render(&posed, None).unwrap();
    let silhouette_difference = actual
        .chunks_exact(4)
        .zip(basic.rgba().chunks_exact(4))
        .filter(|(a, b)| foreground(a) != foreground(b))
        .count();
    assert!(
        silhouette_difference < 240,
        "{level:?} pose differs from Basic at {silhouette_difference} pixels"
    );
    assert_eq!(renderer.frame_stats().pipelines_made_during_play, 0);
}

#[test]
fn full_draws_the_bent_strip_like_basic() {
    pose_matches_reference(RenderLevel::Full);
}

#[test]
fn standard_draws_the_bent_strip_like_basic() {
    pose_matches_reference(RenderLevel::Standard);
}

fn mirrored_world(reference: bool) -> World {
    let mut world = posed_strip::strip_world(reference);
    let root = world.query::<ModelInstance>()[0].0;
    world
        .get_component_mut::<Transform3D>(root)
        .unwrap()
        .scale
        .x = -1.0;
    let strip = world.query::<Mesh3D>()[0].0;
    world
        .get_component_mut::<Mesh3D>(strip)
        .unwrap()
        .material
        .double_sided = false;
    let camera = world.get_resource_mut::<Camera3D>().unwrap();
    camera.position.x = 0.5;
    camera.target.x = 0.5;
    world
}

#[test]
fn a_mirrored_skinned_model_keeps_its_front_faces() {
    let expected = FrameDesc::extract(&mirrored_world(true));
    let actual = FrameDesc::extract(&mirrored_world(false));
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let reference = renderer.render_to_rgba8(&expected, None).unwrap();
        let posed = renderer.render_to_rgba8(&actual, None).unwrap();
        assert!(
            reference
                .chunks_exact(4)
                .filter(|pixel| foreground(pixel))
                .count()
                > 1000
        );
        assert!(
            different_pixels(&reference, &posed, 6) <= 32,
            "{level:?} mirrored pose"
        );
    }
    let mut basic = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    basic.render(&expected, None).unwrap();
    let reference = basic.rgba().to_vec();
    basic.render(&actual, None).unwrap();
    assert!(
        different_pixels(&reference, basic.rgba(), 3) <= 8,
        "Basic mirrored pose"
    );
}

fn lit_world(reference: bool) -> World {
    let mut world = posed_strip::strip_world(reference);
    world.insert_resource(Camera3D {
        position: Vec3::new(1.2, 2.8, 4.5),
        target: Vec3::new(-0.5, 0.4, 0.0),
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: Vec3::new(0.6, -1.0, -2.0),
        intensity: 3.0,
        shadows: true,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::rgb(0.4, 0.4, 0.4),
        ground_ambient: Color::rgb(0.4, 0.4, 0.4),
        ..Default::default()
    });
    let floor = world.spawn();
    world.insert_component(
        floor,
        Transform3D::from_xyz(0.0, -0.02, 0.0).with_scale(Vec3::new(8.0, 1.0, 8.0)),
    );
    world.insert_component(
        floor,
        Mesh3D::new(MeshShape3D::Plane, Material3D::pbr(Color::WHITE, 0.0, 0.8)),
    );
    world
}

#[test]
fn the_bent_strip_casts_the_shadow_of_its_pose() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let mut reference = FrameDesc::extract(&lit_world(true));
        let mut posed = FrameDesc::extract(&lit_world(false));
        reference.graphics.ambient_occlusion = AmbientOcclusion::Off;
        posed.graphics.ambient_occlusion = AmbientOcclusion::Off;
        reference.graphics.shadow_quality = ShadowQuality::Off;
        let unshadowed = renderer.render_to_rgba8(&reference, None).unwrap();
        reference.graphics.shadow_quality = ShadowQuality::High;
        posed.graphics.shadow_quality = ShadowQuality::High;
        let expected = renderer.render_to_rgba8(&reference, None).unwrap();
        let actual = renderer.render_to_rgba8(&posed, None).unwrap();
        assert!(
            different_pixels(&unshadowed, &expected, 15) > 40,
            "{level:?} reference casts a shadow"
        );
        assert!(
            different_pixels(&expected, &actual, 12) <= 60,
            "{level:?} posed shadow"
        );
    }
}

#[test]
fn ambient_occlusion_uses_the_bent_pose_in_its_prepass() {
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Full)).unwrap();
    if renderer.caps().limits.max_storage_textures_per_shader_stage < 5 {
        return;
    }
    let mut reference = FrameDesc::extract(&lit_world(true));
    let mut posed = FrameDesc::extract(&lit_world(false));
    reference.graphics.shadow_quality = ShadowQuality::Off;
    posed.graphics.shadow_quality = ShadowQuality::Off;
    reference.graphics.ambient_occlusion = AmbientOcclusion::Off;
    let no_ao = renderer.render_to_rgba8(&reference, None).unwrap();
    reference.graphics.ambient_occlusion = AmbientOcclusion::High;
    posed.graphics.ambient_occlusion = AmbientOcclusion::High;
    let expected = renderer.render_to_rgba8(&reference, None).unwrap();
    let actual = renderer.render_to_rgba8(&posed, None).unwrap();
    assert!(
        different_pixels(&no_ao, &expected, 4) > 40,
        "reference has visible AO"
    );
    assert!(different_pixels(&expected, &actual, 6) <= 60, "posed AO");
}

fn two_instances(reference: bool, displacement: Vec3, blend: bool) -> FrameDesc {
    use phi_core::Name;
    use phi_scene::{descendants, spawn_model, ModelInstanceNode};
    let mut world = posed_strip::strip_world(reference);
    let node: ModelInstanceNode = serde_json::from_value(serde_json::json!({
        "model": posed_strip::STRIP_PATH,
        "transform3d": { "position": displacement.to_array() }
    }))
    .unwrap();
    let second = spawn_model(&mut world, &node, None).unwrap();
    if !reference {
        let tip = descendants(&world, second)
            .into_iter()
            .find(|&entity| {
                world
                    .get_component::<Name>(entity)
                    .is_some_and(|name| name.0 == "Tip")
            })
            .unwrap();
        world
            .get_component_mut::<Transform3D>(tip)
            .unwrap()
            .rotation = phi_core::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    }
    let second_mesh = descendants(&world, second)
        .into_iter()
        .find(|&entity| world.get_component::<Mesh3D>(entity).is_some())
        .unwrap();
    let meshes: Vec<_> = world
        .query::<Mesh3D>()
        .iter()
        .map(|(entity, _)| *entity)
        .collect();
    for entity in meshes {
        let material = &mut world.get_component_mut::<Mesh3D>(entity).unwrap().material;
        *material = Material3D::emissive(Color::rgb(0.1, 0.8, 0.3), 2.0);
        material.double_sided = true;
        if blend {
            material.alpha_mode = phi_scene::AlphaMode::Blend;
            material.albedo.a = 0.5;
            if entity == second_mesh {
                material.emissive = Color::rgb(0.1, 0.3, 0.9);
            }
        }
    }
    let camera = world.get_resource_mut::<Camera3D>().unwrap();
    camera.position = Vec3::new(0.8, 1.0, 6.0);
    camera.target = Vec3::new(0.8, 1.0, 0.0);
    FrameDesc::extract(&world)
}

#[test]
fn two_skins_of_the_same_mesh_use_separate_aligned_joint_ranges() {
    let reference = two_instances(true, Vec3::new(2.6, 0.0, 0.0), false);
    let posed = two_instances(false, Vec3::new(2.6, 0.0, 0.0), false);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let expected = renderer.render_to_rgba8(&reference, None).unwrap();
        let actual = renderer.render_to_rgba8(&posed, None).unwrap();
        let different = different_pixels(&expected, &actual, 6);
        assert!(
            different <= 50,
            "{level:?} joint ranges differ at {different} pixels"
        );
    }
}

#[test]
fn transparent_skins_sort_by_posed_depth_with_rigid_meshes() {
    let offset = Vec3::new(0.0, 0.0, 0.7);
    let mut reference = two_instances(true, offset, true);
    let mut posed = two_instances(false, offset, true);
    let mut material = Material3D::emissive(Color::rgb(0.8, 0.1, 0.2), 2.0);
    material.albedo.a = 0.5;
    material.alpha_mode = phi_scene::AlphaMode::Blend;
    material.double_sided = true;
    let rigid = phi_render::MeshInstanceDesc {
        entity: None,
        layer_bit: 1,
        mesh: phi_scene::MeshSource3D::Shape(MeshShape3D::Plane),
        transform: phi_core::Mat4::from_scale_rotation_translation(
            Vec3::splat(2.0),
            phi_core::Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            Vec3::new(-0.5, 0.9, 0.3),
        ),
        material,
        not_shadow_caster: false,
        not_shadow_receiver: false,
        skin: None,
    };
    reference.meshes.push(rigid);
    posed.meshes.push(rigid);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let expected = renderer.render_to_rgba8(&reference, None).unwrap();
        let forward = renderer.render_to_rgba8(&posed, None).unwrap();
        assert!(
            different_pixels(&expected, &forward, 6) <= 60,
            "{level:?} blend order"
        );
        posed.meshes.reverse();
        let reverse = renderer.render_to_rgba8(&posed, None).unwrap();
        assert_eq!(
            forward, reverse,
            "{level:?} blend order is independent of query order"
        );
    }
}

#[test]
fn invalid_skin_data_skips_only_that_skin_on_all_levels() {
    let valid = two_instances(false, Vec3::new(2.6, 0.0, 0.0), false);
    let mut reference = valid.clone();
    reference.meshes.remove(0);

    let mut invalid_range = valid.clone();
    invalid_range.meshes[0].skin.as_mut().unwrap().first_joint = 999;
    let mut invalid_joint = valid.clone();
    invalid_joint.meshes[0].skin.as_mut().unwrap().joint_count = 1;
    let mut empty_palette = valid.clone();
    empty_palette.meshes[0].skin.as_mut().unwrap().joint_count = 0;
    let mut missing_attributes = valid;
    missing_attributes.meshes[0].mesh = phi_scene::MeshSource3D::Shape(MeshShape3D::Cube);
    let cases = [
        invalid_range,
        invalid_joint,
        empty_palette,
        missing_attributes,
    ];

    let mut basic = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    basic.render(&reference, None).unwrap();
    let expected = basic.rgba().to_vec();
    assert!(expected.chunks_exact(4).filter(|p| foreground(p)).count() > 100);
    for frame in &cases {
        basic.render(frame, None).unwrap();
        assert_eq!(basic.rgba(), expected);
    }
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let expected = renderer.render_to_rgba8(&reference, None).unwrap();
        assert!(expected.chunks_exact(4).filter(|p| foreground(p)).count() > 100);
        for frame in &cases {
            let actual = renderer.render_to_rgba8(frame, None).unwrap();
            assert_eq!(actual, expected, "{level:?} healthy skin differs");
        }
    }
}

#[cfg(feature = "shader-composer")]
#[test]
fn a_game_surface_shader_draws_an_imported_skinned_mesh() {
    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_scene::{GameMaterial, GameMaterialLoader};
    use std::time::Duration;

    const MATERIAL: &str = "assets/materials/strip.mat";
    const SHADER: &str = "assets/shaders/strip.wesl";
    let reader = MemoryReader::default();
    let (root, bytes) = posed_strip::mesh::skinned_mesh();
    reader
        .insert(posed_strip::STRIP_PATH, posed_strip::glb::glb(root, bytes))
        .unwrap();
    reader
        .insert(
            MATERIAL,
            format!(r#"{{"kind":"mesh","shader":"{SHADER}"}}"#).into_bytes(),
        )
        .unwrap();
    reader
        .insert(
            SHADER,
            br#"
import phi::material::hooks::{Surface, SurfaceInput};
fn surface(input: SurfaceInput) -> Surface {
    var s = input.surface;
    s.albedo = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    s.emissive = vec3<f32>(0.0, 1.5, 0.0);
    return s;
}
"#
            .to_vec(),
        )
        .unwrap();
    let mut world = posed_strip::strip_world_from_reader(reader);
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    server.add_loader(GameMaterialLoader);
    let file = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    let mesh = world.query::<Mesh3D>()[0].0;
    let material = &mut world.get_component_mut::<Mesh3D>(mesh).unwrap().material;
    *material = Material3D {
        double_sided: true,
        file: Some(file),
        ..Material3D::emissive(Color::rgb(1.0, 0.0, 0.0), 1.5)
    };
    let frame = FrameDesc::extract(&world);
    assert!(frame.meshes[0].skin.is_some());
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(
            pixels
                .chunks_exact(4)
                .filter(|pixel| foreground(pixel))
                .count()
                > 1000,
            "{level:?} did not use the game shader on the skinned mesh"
        );
    }
}
