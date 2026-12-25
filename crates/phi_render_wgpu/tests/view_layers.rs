use phi_core::{Color, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    load_scene_into_world, RenderTextureId, RenderTextureSize, RenderTextures, SceneDocument,
    ViewLayerNames,
};
use serde_json::{json, Value};

#[path = "support/point_shadow_scene.rs"]
mod point_shadow_scene;
#[path = "support/texture_capture.rs"]
mod texture_capture;

const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;
const PORTAL: &str = "portal";

fn world(main_layers: Value) -> (World, RenderTextureId) {
    let mut world = World::new();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(96, 64))].into())
            .unwrap();
    let target = textures.get("view").unwrap().0;
    world.insert_resource(textures);
    world.insert_resource(ViewLayerNames::new(vec![PORTAL.to_owned()]).unwrap());
    let red = Color::rgb(1.0, 0.0, 0.0);
    let green = Color::rgb(0.0, 1.0, 0.0);
    let cube = |x, colour| {
        json!({
            "transform3d": {"position": [x,0,0], "rotation":[0,0,0,1], "scale":[0.6,0.6,0.6]},
            "mesh3d": {"shape":"cube", "material":{
                "albedo":Color::BLACK, "emissive":colour, "emissive_strength":2.0,
                "metallic":0.0, "roughness":1.0
            }, "visible":true}
        })
    };
    let mut portal = cube(0.8, green);
    portal["view_layer"] = json!(PORTAL);
    let scene: SceneDocument = serde_json::from_value(json!({
        "version":19,
        "camera3d":{"position":[0,0,4],"target":[0,0,0],"up":[0,1,0],
                    "fov_y_degrees":50,"near":0.1,"far":200,"layers":main_layers},
        "environment":{"sky_zenith":Color::BLACK,"sky_horizon":Color::BLACK,
                       "sky_ambient":Color::BLACK,"ground_ambient":Color::BLACK},
        "post_process":{"bloom_enabled":false},
        "entities":[
            {"name":"Texture camera","transform3d":{"position":[0,0,4],"rotation":[0,0,0,1],"scale":[1,1,1]},
             "texture_camera3d":{"target":"view","clear":{"color":Color::BLACK},"layers":["default"]}},
            cube(-0.8, red),
            portal
        ]
    })).unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    (world, target)
}

fn colours(pixels: &[u8]) -> (usize, usize) {
    let count = |channel: usize| {
        pixels
            .chunks_exact(4)
            .filter(|p| {
                p[channel].saturating_sub(p[1 - channel]) > 40
                    && p[channel].saturating_sub(p[2]) > 40
            })
            .count()
    };
    (count(0), count(1))
}

#[test]
fn a_portal_layer_draws_in_the_main_view_but_not_the_texture_view() {
    let (world, target) = world(json!("all"));
    let frame = FrameDesc::extract(&world);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let main = renderer.render_to_rgba8(&frame, None).unwrap();
        let (red, green) = colours(&main);
        assert!(red > 100 && green > 100, "{level:?} main {red} {green}");
        let texture = renderer.read_render_texture(target).unwrap();
        let count = |channel: usize| {
            texture
                .pixels
                .iter()
                .filter(|p| p[channel] > 0.5 && p[1 - channel] < 0.1 && p[2] < 0.1)
                .count()
        };
        assert!(count(0) > 25, "{level:?} texture red");
        assert_eq!(count(1), 0, "{level:?} texture green");
        save_main(&main, &format!("{level:?}-main-all.png"));
        if let Some(path) = capture_path(&format!("{level:?}-texture-default.png")) {
            texture_capture::save(&texture, &path);
        }
    }
}

#[test]
fn the_gpu_main_camera_can_hide_a_layer() {
    let (world, _) = world(json!(["default"]));
    let frame = FrameDesc::extract(&world);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        let (red, green) = colours(&pixels);
        assert!(red > 100, "{level:?} red pixels");
        assert_eq!(green, 0, "{level:?} green pixels");
        save_main(&pixels, &format!("{level:?}-main-default.png"));
    }
}

#[test]
fn the_basic_main_camera_can_hide_a_layer() {
    let (world, _) = world(json!(["default"]));
    let frame = FrameDesc::extract(&world);
    let mut basic = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    basic.render(&frame, None).unwrap();
    let (red, green) = colours(basic.rgba());
    assert!(red > 100, "Basic red pixels");
    assert_eq!(green, 0, "Basic green pixels");
    save_main(basic.rgba(), "Basic-main-default.png");
}

fn sprite_frame(selection: phi_scene::ViewLayerSelection) -> FrameDesc {
    use phi_core::Transform2D;
    use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D};

    let mut world = World::new();
    let names = ViewLayerNames::new(vec![PORTAL.to_owned()]).unwrap();
    let portal = names.layer(PORTAL).unwrap();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        half_height: 3.0,
        layers: names.mask(&selection).unwrap(),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let red = world.spawn();
    world.insert_component(red, Transform2D::from_xy(-1.2, 0.0).with_scale(1.0, 1.0));
    world.insert_component(
        red,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(Color::rgb(1.0, 0.0, 0.0), 2.0, Shape2D::Quad)
        },
    );
    let green = world.spawn();
    world.insert_component(green, Transform2D::from_xy(1.2, 0.0).with_scale(1.0, 1.0));
    world.insert_component(
        green,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(Color::rgb(0.0, 1.0, 0.0), 2.0, Shape2D::Quad)
        },
    );
    world.insert_component(green, portal);
    FrameDesc::extract(&world)
}

#[test]
fn the_gpu_main_2d_camera_can_hide_a_sprite_layer() {
    use phi_scene::ViewLayerSelection;

    let all = sprite_frame(ViewLayerSelection::All);
    let filtered = sprite_frame(ViewLayerSelection::Names(vec!["default".to_owned()]));
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let (red, green) = colours(&renderer.render_to_rgba8(&all, None).unwrap());
        assert!(red > 100 && green > 100, "{level:?}: {red} {green}");
        let pixels = renderer.render_to_rgba8(&filtered, None).unwrap();
        let (red, green) = colours(&pixels);
        assert!(red > 100, "{level:?} red pixels");
        assert_eq!(green, 0, "{level:?} green pixels");
        save_main(&pixels, &format!("{level:?}-sprites-default.png"));
    }
}

#[test]
fn the_basic_main_2d_camera_can_hide_a_sprite_layer() {
    use phi_scene::ViewLayerSelection;

    let all = sprite_frame(ViewLayerSelection::All);
    let filtered = sprite_frame(ViewLayerSelection::Names(vec!["default".to_owned()]));
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    renderer.render(&all, None).unwrap();
    let (red, green) = colours(renderer.rgba());
    assert!(red > 100 && green > 100, "Basic: {red} {green}");
    renderer.render(&filtered, None).unwrap();
    let (red, green) = colours(renderer.rgba());
    assert!(red > 100, "Basic red pixels");
    assert_eq!(green, 0, "Basic green pixels");
    save_main(renderer.rgba(), "Basic-sprites-default.png");
}

fn capture_path(name: &str) -> Option<std::path::PathBuf> {
    let dir = std::path::PathBuf::from(std::env::var_os("PHI_VIEW_LAYER_CAPTURE_DIR")?);
    std::fs::create_dir_all(&dir).unwrap();
    Some(dir.join(name))
}

fn save_main(pixels: &[u8], name: &str) {
    if let Some(path) = capture_path(name) {
        image::save_buffer(path, pixels, WIDTH, HEIGHT, image::ColorType::Rgba8).unwrap();
    }
}

#[test]
fn a_hidden_mesh_still_casts_a_shadow_in_the_shared_atlas() {
    use phi_render::{AmbientOcclusion, ShadowQuality};
    use phi_scene::{Material3D, MeshShape3D, MeshSource3D, ViewLayerSelection};

    let names = ViewLayerNames::new(vec![PORTAL.to_owned()]).unwrap();
    let mut frame = point_shadow_scene::frame(true);
    frame.camera_3d.layer_mask = names
        .mask(&ViewLayerSelection::Names(vec!["default".to_owned()]))
        .unwrap();
    frame.graphics.shadow_quality = ShadowQuality::High;
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    let cube = frame
        .meshes
        .iter_mut()
        .find(|mesh| mesh.mesh == MeshSource3D::Shape(MeshShape3D::Cube))
        .unwrap();
    cube.layer_bit = names.layer(PORTAL).unwrap().bit();
    cube.material = Material3D::emissive(Color::rgb(0.0, 1.0, 0.0), 2.0);
    let mut no_caster = frame.clone();
    no_caster
        .meshes
        .iter_mut()
        .find(|mesh| mesh.mesh == MeshSource3D::Shape(MeshShape3D::Cube))
        .unwrap()
        .not_shadow_caster = true;
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let shadowed = renderer.render_to_rgba8(&frame, None).unwrap();
        let lit = renderer.render_to_rgba8(&no_caster, None).unwrap();
        assert_eq!(colours(&shadowed).1, 0, "{level:?} hidden green cube");
        let darker = lit
            .chunks_exact(4)
            .zip(shadowed.chunks_exact(4))
            .filter(|(a, b)| a[0].saturating_sub(b[0]) > 20)
            .count();
        assert!(darker > 100, "{level:?} only {darker} shadow pixels");
    }
}

#[test]
fn a_light_on_a_hidden_layer_lights_the_main_and_texture_views() {
    use phi_core::Transform3D;
    use phi_scene::{DirectionalLight, Material3D, Mesh3D, PointLight, ViewLayer};

    let (mut world, target) = world(json!(["default"]));
    let portal = world
        .get_resource::<ViewLayerNames>()
        .unwrap()
        .layer(PORTAL)
        .unwrap();
    let mesh = world
        .query::<Mesh3D>()
        .into_iter()
        .find(|(entity, _)| world.get_component::<ViewLayer>(*entity).is_none())
        .unwrap()
        .0;
    world.get_component_mut::<Mesh3D>(mesh).unwrap().material = Material3D::default();
    world
        .get_resource_mut::<DirectionalLight>()
        .unwrap()
        .intensity = 0.0;
    let light = world.spawn();
    world.insert_component(light, Transform3D::from_xyz(-0.8, 0.8, 2.0));
    world.insert_component(light, PointLight::new(Color::WHITE, 12.0, 6.0));
    world.insert_component(light, portal);
    let hidden = FrameDesc::extract(&world);
    world.remove_component::<ViewLayer>(light);
    let shown = FrameDesc::extract(&world);
    let mut unlit = shown.clone();
    unlit.point_lights.clear();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let lit = renderer.render_to_rgba8(&hidden, None).unwrap();
        let texture = renderer.read_render_texture(target).unwrap().pixels;
        assert!(
            lit == renderer.render_to_rgba8(&shown, None).unwrap(),
            "{level:?} light layer changed the main view"
        );
        assert!(
            texture == renderer.read_render_texture(target).unwrap().pixels,
            "{level:?} light layer changed the texture view"
        );
        assert!(
            lit != renderer.render_to_rgba8(&unlit, None).unwrap(),
            "{level:?} the light must light the mesh"
        );
    }
    let mut renderer = phi_render_cpu::CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    renderer.render(&hidden, None).unwrap();
    let lit = renderer.rgba().to_vec();
    renderer.render(&shown, None).unwrap();
    assert!(
        lit == renderer.rgba(),
        "Basic light layer changed the main view"
    );
    renderer.render(&unlit, None).unwrap();
    assert!(lit != renderer.rgba(), "Basic light must light the mesh");
}
