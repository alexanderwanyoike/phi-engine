//! Tests that an unlit surface shows only its own colours.

use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::{HeadlessRenderer, RenderTextureReadback};
use phi_scene::{
    Camera3D, CameraClear, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D,
    PostProcessSettings, RenderTextureId, RenderTextureSize, RenderTextures, TextureCamera3D,
    TextureLink, TextureMapping,
};

const LEVELS: [RenderLevel; 2] = [RenderLevel::Full, RenderLevel::Standard];

fn camera(world: &mut World, target: RenderTextureId, order: i32) {
    let camera = world.spawn();
    world.insert_component(
        camera,
        TextureCamera3D {
            order,
            clear: CameraClear::Color(Color::BLACK),
            ..TextureCamera3D::new(target)
        },
    );
    world.insert_component(camera, Transform3D::from_xyz(0.0, 0.0, 4.0));
}

fn cube(world: &mut World, position: Vec3, scale: Vec3, material: Material3D) {
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D {
            position,
            scale,
            ..Default::default()
        },
    );
    world.insert_component(entity, Mesh3D::new(MeshShape3D::Cube, material));
}

/// A rift disk that shows the view of a texture camera, under a bright sun, ambient light and
/// sky light. The "view" camera sees a green cube. The "result" camera sees the disk.
fn rift(fog_density: f32) -> (World, RenderTextureId, RenderTextureId) {
    let mut world = World::new();
    let textures = RenderTextures::new(
        [
            ("view".to_owned(), RenderTextureSize::Pixels(96, 64)),
            ("result".to_owned(), RenderTextureSize::Pixels(96, 64)),
        ]
        .into(),
    )
    .unwrap();
    let view = textures.get("view").unwrap().0;
    let result = textures.get("result").unwrap().0;
    world.insert_resource(textures);
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: Vec3::new(0.2, -0.3, -1.0),
        intensity: 3.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::rgb(0.5, 0.5, 0.5),
        ground_ambient: Color::rgb(0.3, 0.3, 0.3),
        sky_light_intensity: 1.0,
        fog_color: Color::rgb(1.0, 0.0, 1.0),
        fog_density,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    camera(&mut world, view, 0);
    camera(&mut world, result, 1);
    cube(
        &mut world,
        Vec3::ZERO,
        Vec3::ONE,
        Material3D {
            albedo: Color::BLACK,
            emissive: Color::rgb(0.2, 0.6, 0.1),
            emissive_strength: 1.0,
            ..Default::default()
        },
    );
    cube(
        &mut world,
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(2.0, 2.0, 0.1),
        Material3D {
            albedo: Color::BLACK,
            emissive: Color::WHITE,
            emissive_strength: 1.0,
            emissive_texture: Some(TextureLink::Render(view)),
            texture_mapping: TextureMapping::Screen,
            unlit: true,
            ..Default::default()
        },
    );
    (world, view, result)
}

fn pixel(texture: &RenderTextureReadback, u: f32, v: f32) -> [f32; 4] {
    texture.pixels[((v * texture.height as f32) as u32 * texture.width
        + (u * texture.width as f32) as u32) as usize]
}

#[test]
fn an_unlit_rift_disk_under_sun_ambient_and_sky_light_equals_its_texture_view() {
    let (world, view, result) = rift(0.0);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let view = renderer.read_render_texture(view).unwrap();
        let result = renderer.read_render_texture(result).unwrap();

        // The first point is on the green cube of the view, and the second is beside it. Both
        // are on the disk in the result.
        for (u, v) in [(0.5, 0.42), (0.5, 0.31)] {
            let expected = pixel(&view, u, v);
            let actual = pixel(&result, u, v);
            assert!(
                actual
                    .iter()
                    .zip(expected)
                    .all(|(a, e)| (a - e).abs() < 0.025),
                "{level:?}: the disk shows {actual:?} where its view has {expected:?}"
            );
        }
    }
}

#[test]
fn dense_fog_covers_an_unlit_mesh() {
    let fogged = |density: f32, albedo: Color| {
        let (mut world, _, result) = rift(density);
        let meshes: Vec<_> = world
            .query::<Mesh3D>()
            .into_iter()
            .map(|(e, _)| e)
            .collect();
        for entity in meshes {
            let mesh = world.get_component_mut::<Mesh3D>(entity).unwrap();
            mesh.material.albedo = albedo;
            mesh.material.emissive = Color::BLACK;
            mesh.material.emissive_texture = None;
        }
        (world, result)
    };
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        let mut centre = |(world, result): (World, RenderTextureId)| {
            renderer
                .render_to_rgba8(&FrameDesc::extract(&world), None)
                .unwrap();
            pixel(&renderer.read_render_texture(result).unwrap(), 0.5, 0.5)
        };
        let actual = centre(fogged(50.0, Color::rgb(0.0, 0.8, 0.0)));
        let expected = centre(fogged(0.0, Color::rgb(1.0, 0.0, 1.0)));
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(a, e)| (a - e).abs() < 0.025),
            "{level:?}: the fogged mesh shows {actual:?}, the fog colour is {expected:?}"
        );
    }
}

#[test]
fn an_unlit_mesh_still_casts_a_shadow() {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 4.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: Vec3::new(0.0, -1.0, -0.05),
        intensity: 1.0,
        shadows: true,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::rgb(0.1, 0.1, 0.1),
        ground_ambient: Color::rgb(0.1, 0.1, 0.1),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    cube(
        &mut world,
        Vec3::new(0.0, -0.05, 0.0),
        Vec3::new(6.0, 0.1, 6.0),
        Material3D::pbr(Color::WHITE, 0.0, 0.8),
    );
    // The camera ray to the centre of the ground passes beside this cube.
    cube(
        &mut world,
        Vec3::new(0.0, 1.5, 0.0),
        Vec3::ONE,
        Material3D {
            unlit: true,
            ..Default::default()
        },
    );
    let with_caster = FrameDesc::extract(&world);
    let mut without_caster = with_caster.clone();
    without_caster.meshes.pop();
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        let mut centre = |frame: &FrameDesc| {
            let pixels = renderer.render_to_rgba8(frame, None).unwrap();
            let start = (90 * 320 + 160) * 4;
            pixels[start..start + 3]
                .iter()
                .map(|&channel| u32::from(channel))
                .sum::<u32>()
        };
        let shadowed = centre(&with_caster);
        let open = centre(&without_caster);
        assert!(
            shadowed + 60 < open,
            "{level:?}: the ground under the unlit cube has {shadowed}, open ground has {open}"
        );
    }
}
