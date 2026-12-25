#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use std::io::Cursor;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Color, Transform3D, Vec3};
use phi_render::{FrameDesc, MaterialState, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    load_scene_into_world, Camera3D, Environment, MaterialFile, PostProcessSettings, PrefabLibrary,
    SceneDocument, ScenePlugin,
};
use serde_json::{json, Value};

const MATERIAL: &str = "assets/materials/paint.mat";
const SHADER: &str = "assets/shaders/paint.wesl";
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;

fn frame(defaults: Value) -> FrameDesc {
    material_frame(
        MemoryReader::default(),
        r#"
import phi::material::hooks::{Surface, SurfaceInput};
struct Params { tint: vec4<f32>, gain: f32 }
@group(3) @binding(10) var<uniform> params: Params;
fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.albedo = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.emissive = params.tint.rgb * params.gain;
    return out;
}
"#,
        defaults,
        json!({"tint":[0.0,1.0,0.0,1.0]}),
    )
}

fn material_frame(
    reader: MemoryReader,
    shader: &str,
    defaults: Value,
    overrides: Value,
) -> FrameDesc {
    reader
        .insert(
            MATERIAL,
            json!({"kind":"mesh", "shader":SHADER, "params": defaults})
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    reader.insert(SHADER, shader.as_bytes().to_vec()).unwrap();
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["file"] = json!(MATERIAL);
    let mut instance = material.clone();
    instance["params"] = overrides;
    let scene: SceneDocument = serde_json::from_value(json!({
        "version":20,
        "entities":[
            {"transform3d":Transform3D::from_xyz(-0.85,0.0,0.0),"mesh3d":{"shape":"cube","material":instance,"visible":true}},
            {"transform3d":Transform3D::from_xyz(0.85,0.0,0.0),"mesh3d":{"shape":"cube","material":material,"visible":true}}
        ]
    })).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold(
        scene
            .asset_paths(
                &PrefabLibrary::default(),
                &phi_scene::CollisionLayerNames::default(),
            )
            .unwrap(),
    );
    server.complete_held().unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    app.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 4.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    app.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        sky_light_intensity: 0.0,
        fog_density: 0.0,
        ..Default::default()
    });
    app.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    FrameDesc::extract(&app.world)
}

fn sample(pixels: &[u8], x: u32) -> [u8; 3] {
    let offset = ((HEIGHT / 2 * WIDTH + x) * 4) as usize;
    pixels[offset..offset + 3].try_into().unwrap()
}

#[test]
fn meshes_that_share_a_material_can_draw_with_distinct_values() {
    let frame = frame(json!({"tint":[1.0,0.0,0.0,1.0],"gain":1.5}));
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        let left = sample(&pixels, WIDTH / 2 - 32);
        let right = sample(&pixels, WIDTH / 2 + 32);
        assert!(
            left[1] > left[0].saturating_add(60),
            "{level:?} override: {left:?}"
        );
        assert!(
            right[0] > right[1].saturating_add(60),
            "{level:?} default: {right:?}"
        );
    }
}

#[test]
fn a_material_error_names_an_invalid_default_parameter() {
    let path = AssetPath::new(MATERIAL).unwrap();
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    for (defaults, name) in [
        (json!({"missing": 2.0}), "missing"),
        (json!({"tint": 2.0}), "tint"),
    ] {
        renderer.render_to_rgba8(&frame(defaults), None).unwrap();
        let states = renderer.material_states();
        let Some(MaterialState::Failed(error)) = states.get(&path) else {
            panic!("expected a material parameter error: {states:?}");
        };
        assert_eq!(error.file, path);
        assert!(error.message.contains(name), "{error}");
    }
}

fn write_texture(reader: &MemoryReader, path: &str, pixels: [u8; 8]) {
    let mut bytes = Cursor::new(Vec::new());
    let image = image::RgbaImage::from_raw(2, 1, pixels.to_vec()).unwrap();
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    reader.insert(path, bytes.into_inner()).unwrap();
}

#[test]
fn material_textures_repeat_and_filter_the_default_and_override_images() {
    const SHARED: &str = "assets/images/shared.png";
    const OVERRIDE: &str = "assets/images/override.png";
    let reader = MemoryReader::default();
    write_texture(&reader, SHARED, [255, 0, 0, 255, 0, 255, 0, 255]);
    write_texture(&reader, OVERRIDE, [0, 0, 255, 255, 0, 255, 255, 255]);
    let frame = material_frame(
        reader,
        r#"
import phi::material::hooks::{Surface, SurfaceInput};
@group(3) @binding(11) var paint_map: texture_2d<f32>;
@group(3) @binding(15) var paint_sampler: sampler;
fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.albedo = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.emissive = 1.5 * textureSample(paint_map, paint_sampler, vec2<f32>(1.5, 0.5)).rgb;
    return out;
}
"#,
        json!({"paintMap": SHARED}),
        json!({"paintMap": OVERRIDE}),
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        let [r, g, b] = sample(&pixels, WIDTH / 2 + 32);
        assert!(
            r > 140 && g > 140 && r.abs_diff(g) < 12 && b < 30,
            "{level:?} default: {:?}",
            [r, g, b]
        );
        let [r, g, b] = sample(&pixels, WIDTH / 2 - 32);
        assert!(
            r < 30 && g > 140 && b > g,
            "{level:?} override: {:?}",
            [r, g, b]
        );
    }
}

#[test]
fn an_image_used_only_by_a_screen_shader_reaches_the_gpu() {
    let reader = MemoryReader::default();
    let path = "assets/images/only.png";
    write_texture(&reader, path, [0, 255, 0, 255, 0, 255, 0, 255]);
    reader.insert(MATERIAL,json!({"kind":"screen","stage":"after-tonemap","shader":SHADER,"params":{"paintMap":path}}).to_string().into_bytes()).unwrap();
    reader
        .insert(
            SHADER,
            br#"
import phi::screen::ScreenInput;
@group(3) @binding(11) var paint_map: texture_2d<f32>;
fn screen(s: ScreenInput) -> vec4<f32> {
    return textureLoad(paint_map,vec2<i32>(0),0);
}
"#
            .to_vec(),
        )
        .unwrap();
    let scene: SceneDocument =
        serde_json::from_value(json!({"version":20,"environment":{"screen_effects":[MATERIAL]}}))
            .unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold(
        scene
            .asset_paths(
                &PrefabLibrary::default(),
                &phi_scene::CollisionLayerNames::default(),
            )
            .unwrap(),
    );
    server.complete_held().unwrap();
    load_scene_into_world(&mut app.world, &scene).unwrap();
    let frame = FrameDesc::extract(&app.world);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        assert_eq!(
            sample(&pixels, WIDTH / 2),
            [0, 255, 0],
            "{level:?} {:?}",
            renderer.material_states()
        );
    }
}

#[test]
fn a_standard_game_material_with_four_textures_fits_the_webgl2_texture_limit() {
    let reader = MemoryReader::default();
    let images = [
        ("assets/images/red.png", [255, 0, 0, 255]),
        ("assets/images/green.png", [0, 255, 0, 255]),
        ("assets/images/blue.png", [0, 0, 255, 255]),
        ("assets/images/grey.png", [64, 64, 64, 255]),
    ];
    for (path, [r, g, b, a]) in images {
        write_texture(&reader, path, [r, g, b, a, r, g, b, a]);
    }
    let frame = material_frame(
        reader,
        r#"
import phi::material::hooks::{Surface, SurfaceInput};
@group(3) @binding(11) var red_map: texture_2d<f32>;
@group(3) @binding(12) var green_map: texture_2d<f32>;
@group(3) @binding(13) var blue_map: texture_2d<f32>;
@group(3) @binding(14) var grey_map: texture_2d<f32>;
@group(3) @binding(15) var maps: sampler;
fn surface(input: SurfaceInput) -> Surface {
    let uv = vec2<f32>(0.5, 0.5);
    var out = input.surface;
    out.albedo = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.emissive = textureSample(red_map, maps, uv).rgb
        + textureSample(green_map, maps, uv).rgb
        + textureSample(blue_map, maps, uv).rgb
        - textureSample(grey_map, maps, uv).rgb;
    return out;
}
"#,
        json!({
            "redMap": images[0].0,
            "greenMap": images[1].0,
            "blueMap": images[2].0,
            "greyMap": images[3].0
        }),
        json!({}),
    );
    // A Standard device has the WebGL2 limits (gpu::required_limits), so wgpu checks the 16
    // sampled textures of the fragment stage when it makes the pipeline layout.
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
    let states = renderer.material_states();
    assert!(
        matches!(
            states.get(&AssetPath::new(MATERIAL).unwrap()),
            Some(MaterialState::Ready)
        ),
        "{states:?}"
    );
    let colour = sample(&pixels, WIDTH / 2 + 32);
    assert!(
        colour.iter().all(|&channel| channel > 150),
        "the four textures give {colour:?}"
    );
}
