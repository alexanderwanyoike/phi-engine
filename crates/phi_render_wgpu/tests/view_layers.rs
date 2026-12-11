use phi_core::{Color, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    load_scene_into_world, RenderTextureId, RenderTextureSize, RenderTextures, SceneDocument,
    ViewLayerNames,
};
use serde_json::{json, Value};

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
    }
}

#[test]
fn the_gpu_main_camera_can_hide_a_layer() {
    let (world, _) = world(json!(["default"]));
    let frame = FrameDesc::extract(&world);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let (red, green) = colours(&renderer.render_to_rgba8(&frame, None).unwrap());
        assert!(red > 100, "{level:?} red pixels");
        assert_eq!(green, 0, "{level:?} green pixels");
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
}

fn sprite_frame(selection: phi_scene::ViewLayerSelection) -> FrameDesc {
    use phi_core::Transform2D;
    use phi_scene::{Camera2D, PostProcessSettings, Shape2D, Sprite2D};

    let mut world = World::new();
    let names = ViewLayerNames::new(vec![PORTAL.to_owned()]).unwrap();
    let portal = names.layer(PORTAL).unwrap();
    world.insert_resource(Camera2D {
        clear_color: Color::BLACK,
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
        Sprite2D::neon(Color::rgb(1.0, 0.0, 0.0), 2.0, Shape2D::Quad),
    );
    let green = world.spawn();
    world.insert_component(green, Transform2D::from_xy(1.2, 0.0).with_scale(1.0, 1.0));
    world.insert_component(
        green,
        Sprite2D::neon(Color::rgb(0.0, 1.0, 0.0), 2.0, Shape2D::Quad),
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
        let (red, green) = colours(&renderer.render_to_rgba8(&filtered, None).unwrap());
        assert!(red > 100, "{level:?} red pixels");
        assert_eq!(green, 0, "{level:?} green pixels");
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
}
