#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::{AmbientOcclusion, FrameDesc, MaterialState, Msaa, RenderAssets, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera3D, GameMaterialLoader, Material3D, Mesh3D, MeshShape3D};
use serde_json::json;
use std::{sync::Arc, time::Duration};

fn scene(effects: &[(&str, &str)], cube: bool) -> FrameDesc {
    let reader = MemoryReader::default();
    let mut server = AssetServer::new(reader.clone());
    server.add_loader(GameMaterialLoader);
    let mut world = World::new();
    if cube {
        world.insert_resource(Camera3D {
            position: Vec3::Z * 4.,
            target: Vec3::ZERO,
            ..Default::default()
        });
        let entity = world.spawn();
        world.insert_component(entity, Transform3D::default());
        world.insert_component(
            entity,
            Mesh3D::new(MeshShape3D::Cube, Material3D::emissive(Color::WHITE, 1.)),
        );
    }
    let mut frame = FrameDesc::extract(&world);
    frame.graphics.msaa = Msaa::Off;
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    frame.post.bloom_enabled = false;
    for (i, (stage, body)) in effects.iter().enumerate() {
        let shader = format!("assets/{i}.wesl");
        let path = format!("assets/{i}.mat");
        let code=format!("import phi::screen::{{ScreenInput, color_at, has_depth, has_normals, depth_at, normal_at}};\nfn screen(input: ScreenInput) -> vec4<f32> {{ {body} }}");
        reader.insert(&shader, code.into_bytes()).unwrap();
        reader
            .insert(
                &path,
                json!({"kind":"screen","shader":shader,"stage":stage})
                    .to_string()
                    .into_bytes(),
            )
            .unwrap();
        frame.screen_effects.push(server.load(&path).unwrap());
        server
            .wait_ready(&[AssetPath::new(&path).unwrap()], Duration::from_secs(2))
            .unwrap();
    }
    frame.assets = Arc::new(RenderAssets {
        materials: server.assets(),
        ..Default::default()
    });
    frame
}

fn centre(renderer: &mut HeadlessRenderer, frame: &FrameDesc) -> [u8; 4] {
    let rgba = renderer.render_to_rgba8(frame, None).unwrap();
    rgba[4 * (32 * 64 + 32)..][..4].try_into().unwrap()
}

#[test]
fn effects_run_in_stage_and_list_order_and_release_the_direct_path() {
    let mut frame = scene(
        &[
            (
                "after-tonemap",
                "return vec4<f32>(0., color_at(input.pixel).r, 0., 1.);",
            ),
            ("before-tonemap", "return vec4<f32>(1.,0.,0.,1.);"),
            ("after-tonemap", "return vec4<f32>(0.,0.,input.color.g,1.);"),
        ],
        false,
    );
    frame.camera_2d.clear_color = Color::BLACK;
    let mut plain = frame.clone();
    plain.screen_effects.clear();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(64, 64, Some(level)).unwrap();
        let expected = centre(&mut renderer, &plain);
        let p = centre(&mut renderer, &frame);
        assert!(
            p[2] > 150 && p[0] < 8 && p[1] < 8,
            "{level:?} {p:?} {:?}",
            renderer.material_states()
        );
        assert_eq!(centre(&mut renderer, &plain), expected);
    }
}

#[test]
fn depth_is_linear_and_the_full_prepass_supplies_world_normals_without_ao() {
    let mut frame = scene(
        &[(
            "after-tonemap",
            r#"
        let d = depth_at(input.pixel);
        let n = normal_at(input.pixel);
        let visible = has_depth() && abs(d - 3.5) < 0.1;
        return vec4<f32>(select(0.,1.,visible),select(0.,1.,has_normals() && n.z > 0.99),select(1.,0.,has_depth()),1.);
    "#,
        )],
        true,
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(64, 64, Some(level)).unwrap();
        let p = centre(&mut renderer, &frame);
        assert!(
            p[0] > 245 && p[2] < 8,
            "{level:?} {p:?} {:?}",
            renderer.material_states()
        );
        assert_eq!(p[1] > 245, level == RenderLevel::Full);
        if level == RenderLevel::Standard && renderer.caps().msaa4_available {
            frame.graphics.msaa = Msaa::X4;
            let p = centre(&mut renderer, &frame);
            assert!(p[2] > 245 && p[0] < 8, "{p:?}");
        }
    }
}

#[test]
fn an_invalid_screen_shader_keeps_the_previous_colour_and_reports_its_file() {
    let mut frame = scene(&[("after-tonemap", "return bad_value;")], false);
    let mut renderer =
        HeadlessRenderer::new_with_level(64, 64, Some(RenderLevel::Standard)).unwrap();
    let actual = centre(&mut renderer, &frame);
    let states = renderer.material_states();
    assert!(
        matches!(
            states.get(&AssetPath::new("assets/0.mat").unwrap()),
            Some(MaterialState::Failed(_))
        ),
        "{states:?}"
    );
    frame.screen_effects.clear();
    assert_eq!(centre(&mut renderer, &frame), actual);
}

#[test]
fn a_screen_effect_follows_the_full_scene_size_after_a_small_resize() {
    let mut renderer = HeadlessRenderer::new_with_level(64, 64, Some(RenderLevel::Full)).unwrap();
    let frame = scene(
        &[("before-tonemap", "return vec4<f32>(1.,0.,0.,1.);")],
        true,
    );
    for size in [64, 2, 48] {
        renderer.resize(size, size).unwrap();
        let image = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(image
            .chunks_exact(4)
            .all(|pixel| pixel[0] > 150 && pixel[1] < 12));
    }
}

#[test]
fn standard_warns_once_for_two_materials_with_the_same_depth_shader() {
    let mut renderer =
        HeadlessRenderer::new_with_level(64, 64, Some(RenderLevel::Standard)).unwrap();
    if !renderer.caps().msaa4_available {
        return;
    }
    let reader = MemoryReader::default();
    let mut server = AssetServer::new(reader.clone());
    server.add_loader(GameMaterialLoader);
    let mut frame = scene(&[], false);
    reader
        .insert(
            "assets/edge.wesl",
            br#"
import phi::screen::{ScreenInput, depth_at};
fn screen(s: ScreenInput) -> vec4<f32> {return vec4<f32>(depth_at(s.pixel));}
"#
            .to_vec(),
        )
        .unwrap();
    for path in ["assets/a.mat", "assets/b.mat"] {
        reader
            .insert(
                path,
                br#"{"kind":"screen","shader":"assets/edge.wesl"}"#.to_vec(),
            )
            .unwrap();
        frame.screen_effects.push(server.load(path).unwrap());
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();
    }
    frame.assets = Arc::new(RenderAssets {
        materials: server.assets(),
        ..Default::default()
    });
    frame.graphics.msaa = Msaa::X4;
    struct Log(Arc<std::sync::Mutex<Vec<u8>>>);
    impl std::io::Write for Log {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let log = Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
    let copy = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || Log(copy.clone()))
        .without_time()
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        centre(&mut renderer, &frame);
        centre(&mut renderer, &frame);
    });
    let output = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    assert_eq!(
        output.matches("assets/edge.wesl reads depth").count(),
        1,
        "{output}"
    );
}
