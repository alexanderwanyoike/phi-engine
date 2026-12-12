use phi_core::{Color, Entity, Name, Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::{HeadlessRenderer, RenderTextureReadback};
use phi_scene::{
    Camera3D, CameraClear, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D,
    PostProcessSettings, RenderTextureId, RenderTextureSize, RenderTextures, TextureCamera3D,
    TextureLink,
};

#[cfg(all(target_os = "linux", feature = "shader-composer"))]
#[path = "material_render_texture/vertex_memory.rs"]
mod vertex_memory;

fn target(world: &mut World, name: &str, order: i32, position: Vec3) -> Entity {
    let id = world
        .get_resource::<RenderTextures>()
        .unwrap()
        .get(name)
        .unwrap()
        .0;
    let camera = world.spawn();
    world.insert_component(camera, Name(format!("{name} camera")));
    world.insert_component(
        camera,
        TextureCamera3D {
            order,
            clear: CameraClear::Color(Color::BLACK),
            ..TextureCamera3D::new(id)
        },
    );
    world.insert_component(
        camera,
        Transform3D {
            position,
            ..Default::default()
        },
    );
    camera
}

fn mesh(world: &mut World, position: Vec3, scale: Vec3, material: Material3D) -> Entity {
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
    entity
}

fn scene() -> (World, RenderTextureId, RenderTextureId, Entity) {
    let mut world = World::new();
    let textures = RenderTextures::new(
        [
            ("source".to_owned(), RenderTextureSize::Scale(0.5)),
            ("result".to_owned(), RenderTextureSize::Pixels(96, 64)),
        ]
        .into(),
    )
    .unwrap();
    let source = textures.get("source").unwrap().0;
    let result = textures.get("result").unwrap().0;
    world.insert_resource(textures);
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    target(&mut world, "source", 0, Vec3::new(0.0, 0.0, 4.0));
    target(&mut world, "result", 1, Vec3::new(0.0, 0.0, 4.0));
    mesh(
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
    let panel = mesh(
        &mut world,
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(2.0, 2.0, 0.1),
        Material3D {
            albedo: Color::BLACK,
            emissive: Color::rgb(0.5, 0.5, 0.5),
            emissive_strength: 1.0,
            emissive_texture: Some(TextureLink::Render(source)),
            ..Default::default()
        },
    );
    world.insert_component(panel, Name("Panel".to_owned()));
    (world, source, result, panel)
}

fn center(texture: &RenderTextureReadback) -> [f32; 4] {
    texture.pixels[(texture.height / 2 * texture.width + texture.width / 2) as usize]
}

fn close(actual: [f32; 4], expected: [f32; 4]) {
    for (a, e) in actual.into_iter().zip(expected) {
        assert!(
            (a - e).abs() < 0.025,
            "{actual:?} differs from {expected:?}"
        );
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
fn attach_texture_parameter(world: &mut World, panel: Entity, shader: &str) {
    use phi_asset::{AssetPath, AssetServer, MemoryReader};
    use phi_scene::{GameMaterial, GameMaterialLoader};

    const MATERIAL: &str = "assets/materials/panel.mat";
    const SHADER: &str = "assets/shaders/panel.wesl";
    let reader = MemoryReader::default();
    reader
        .insert(
            MATERIAL,
            serde_json::json!({
                "kind": "mesh",
                "shader": SHADER,
                "params": {"paintMap": {"render_texture": "source"}}
            })
            .to_string()
            .into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, shader.as_bytes().to_vec()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    let material = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(
            &[AssetPath::new(MATERIAL).unwrap()],
            std::time::Duration::from_secs(2),
        )
        .unwrap();
    world.insert_resource(server);
    let surface = &mut world.get_component_mut::<Mesh3D>(panel).unwrap().material;
    surface.file = Some(material);
    surface.emissive_texture = None;
}

#[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
#[test]
fn a_texture_parameter_skips_feedback_and_samples_the_replacement_target() {
    let (mut world, source, result, panel) = scene();
    attach_texture_parameter(
        &mut world,
        panel,
        r#"
import phi::material::hooks::{Surface, SurfaceInput};
@group(3) @binding(11) var paint_map: texture_2d<f32>;
@group(3) @binding(15) var paint_sampler: sampler;
fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.emissive = 0.5 * textureSample(paint_map, paint_sampler, vec2<f32>(0.5)).rgb;
    return out;
}
"#,
    );

    let frame = FrameDesc::extract(&world);
    assert_eq!(
        frame.texture_entity_names.get(&panel).map(String::as_str),
        Some("Panel")
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
        close(
            center(&renderer.read_render_texture(source).unwrap()),
            [0.2, 0.6, 0.1, 1.0],
        );
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.1, 0.3, 0.05, 1.0],
        );
        renderer.resize(640, 360).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
        let replacement = renderer.read_render_texture(source).unwrap();
        assert_eq!((replacement.width, replacement.height), (320, 180));
        close(center(&replacement), [0.2, 0.6, 0.1, 1.0]);
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.1, 0.3, 0.05, 1.0],
        );
    }
}

#[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
#[test]
fn an_unused_texture_parameter_does_not_hide_the_mesh_from_its_camera() {
    for shader in [
        "@group(3) @binding(11) var paint_map: texture_2d<f32>;",
        r#"
import phi::material::hooks::{Surface, SurfaceInput};
@group(3) @binding(11) var paint_map: texture_2d<f32>;
fn surface(input: SurfaceInput) -> Surface { return input.surface; }
"#,
        r#"
import phi::material::hooks::{Surface, SurfaceInput};
@group(3) @binding(11) var paint_map: texture_2d<f32>;
fn surface(input: SurfaceInput) -> Surface { return input.surface; }
@fragment
fn preview() -> @location(0) vec4<f32> {
    return textureLoad(paint_map, vec2<i32>(0), 0);
}
"#,
    ] {
        let (mut world, source, _, panel) = scene();
        attach_texture_parameter(&mut world, panel, shader);
        let frame = FrameDesc::extract(&world);
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
            renderer.render_to_rgba8(&frame, None).unwrap();
            close(
                center(&renderer.read_render_texture(source).unwrap()),
                [0.5, 0.5, 0.5, 1.0],
            );
        }
    }
}

#[test]
fn a_material_samples_a_render_texture_without_drawing_into_its_own_binding() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let (mut world, source, result, panel) = scene();
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        let frame = FrameDesc::extract(&world);
        let main = renderer.render_to_rgba8(&frame, None).unwrap();
        let source_texture = renderer.read_render_texture(source).unwrap();
        // The near panel must not hide the cube from the camera that writes its texture.
        close(center(&source_texture), [0.2, 0.6, 0.1, 1.0]);
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.1, 0.3, 0.05, 1.0],
        );

        let center = ((180 / 2 * 320 + 320 / 2) * 4) as usize;
        assert!(main[center + 1] > main[center] + 20);
        assert!(main[center + 1] > main[center + 2] + 20);

        // The cache must bind the replacement target after a change in output size.
        let cube = world
            .query::<Mesh3D>()
            .into_iter()
            .find(|(entity, _)| *entity != panel)
            .unwrap()
            .0;
        world
            .get_component_mut::<Mesh3D>(cube)
            .unwrap()
            .material
            .emissive = Color::rgb(0.6, 0.1, 0.2);
        renderer.resize(640, 360).unwrap();
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        assert_eq!(renderer.read_render_texture(source).unwrap().width, 320);
        close(
            self::center(&renderer.read_render_texture(result).unwrap()),
            [0.3, 0.05, 0.1, 1.0],
        );
    }
}

#[test]
fn basic_draws_the_material_factors_without_sampling_a_render_texture() {
    let (world, _, _, _) = scene();
    let mut frame = FrameDesc::extract(&world);
    let mut renderer = phi_render_cpu::CpuRenderer::new(320, 180).unwrap();
    renderer.render(&frame, None).unwrap();
    let actual = renderer.rgba().to_vec();
    for mesh in &mut frame.meshes {
        mesh.material.emissive_texture = None;
    }
    renderer.render(&frame, None).unwrap();
    assert_eq!(renderer.rgba(), actual);
}

#[test]
fn the_base_colour_map_uses_linear_render_texture_colour_with_the_material_factor() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let (mut world, source, result, panel) = scene();
        world.insert_resource(DirectionalLight {
            direction: Vec3::NEG_Z,
            intensity: 2.0,
            color: Color::WHITE,
            ..Default::default()
        });
        let factor = Color::rgb(0.5, 0.4, 0.3);
        let material = &mut world.get_component_mut::<Mesh3D>(panel).unwrap().material;
        material.albedo = factor;
        material.base_color_texture = Some(TextureLink::Render(source));
        material.emissive = Color::BLACK;
        material.emissive_texture = None;
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let actual = center(&renderer.read_render_texture(result).unwrap());
        let [r, g, b, _] = center(&renderer.read_render_texture(source).unwrap());

        let material = &mut world.get_component_mut::<Mesh3D>(panel).unwrap().material;
        material.base_color_texture = None;
        material.albedo = Color::rgb(factor.r * r, factor.g * g, factor.b * b);
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        close(
            actual,
            center(&renderer.read_render_texture(result).unwrap()),
        );
    }
}

#[test]
fn screen_mapping_uses_each_views_pixel_size_instead_of_mesh_uvs() {
    use phi_scene::TextureMapping;
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let (mut world, source, result, panel) = scene();
        world
            .get_component_mut::<Mesh3D>(panel)
            .unwrap()
            .material
            .texture_mapping = TextureMapping::Screen;
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        let screen = renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let input = renderer.read_render_texture(source).unwrap();
        let output = renderer.read_render_texture(result).unwrap();

        // Both points lie on the panel. The first is in the green cube's projection;
        // the second is outside it. The views have different pixel sizes.
        let image_pixel = |texture: &RenderTextureReadback, u: f32, v: f32| {
            texture.pixels[((v * texture.height as f32) as u32 * texture.width
                + (u * texture.width as f32) as u32) as usize]
        };
        let direct = image_pixel(&input, 0.5, 0.39);
        assert!(direct[1] > 0.5, "{direct:?}");
        close(
            image_pixel(&output, 0.5, 0.39),
            [direct[0] * 0.5, direct[1] * 0.5, direct[2] * 0.5, 1.0],
        );
        close(image_pixel(&output, 0.5, 0.31), [0.0, 0.0, 0.0, 1.0]);
        let pixel = |bytes: &[u8], u: f32, v: f32| {
            let i = (((v * 180.0) as usize * 320) + (u * 320.0) as usize) * 4;
            [bytes[i], bytes[i + 1], bytes[i + 2]]
        };
        let colour = pixel(&screen, 0.5, 0.39);
        assert!(colour[1] > colour[0] + 20, "{level:?}: {colour:?}");
        assert!(pixel(&screen, 0.5, 0.31)[1] < 10);

        world
            .get_component_mut::<Mesh3D>(panel)
            .unwrap()
            .material
            .texture_mapping = TextureMapping::Mesh;
        let mesh = renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        assert_ne!(screen, mesh, "{level:?}");
    }
}

#[test]
fn a_view_sampling_a_later_camera_gets_its_previous_picture() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let (mut world, source, result, panel) = scene();
        let camera = world
            .query::<TextureCamera3D>()
            .into_iter()
            .find(|(_, camera)| camera.target == source)
            .unwrap()
            .0;
        world
            .get_component_mut::<TextureCamera3D>(camera)
            .unwrap()
            .order = 2;
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.0, 0.0, 0.0, 1.0],
        );

        let cube = world
            .query::<Mesh3D>()
            .into_iter()
            .find(|(entity, _)| *entity != panel)
            .unwrap()
            .0;
        world
            .get_component_mut::<Mesh3D>(cube)
            .unwrap()
            .material
            .emissive = Color::rgb(0.6, 0.1, 0.2);
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        close(
            center(&renderer.read_render_texture(source).unwrap()),
            [0.6, 0.1, 0.2, 1.0],
        );
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.1, 0.3, 0.05, 1.0],
        );

        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        close(
            center(&renderer.read_render_texture(result).unwrap()),
            [0.3, 0.05, 0.1, 1.0],
        );
    }
}

#[test]
fn the_emissive_map_adds_its_colour_independent_of_the_surface_lighting() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let (mut world, source, result, panel) = scene();
        world.insert_resource(DirectionalLight {
            direction: Vec3::NEG_Z,
            intensity: 2.0,
            color: Color::WHITE,
            ..Default::default()
        });
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let [r, g, b, _] = center(&renderer.read_render_texture(source).unwrap());
        let with_emissive = center(&renderer.read_render_texture(result).unwrap());

        world
            .get_component_mut::<Mesh3D>(panel)
            .unwrap()
            .material
            .emissive_strength = 0.0;
        renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .unwrap();
        let reflection = center(&renderer.read_render_texture(result).unwrap());
        assert!(reflection[0] > 0.02, "{level:?}: {reflection:?}");
        let emitted = std::array::from_fn(|i| with_emissive[i] - reflection[i]);
        close(emitted, [r * 0.5, g * 0.5, b * 0.5, 0.0]);
    }
}
