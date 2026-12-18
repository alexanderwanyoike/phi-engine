#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
// This test has its own binary. tracing caches the interest of a log line for all threads, so another
// test that reaches the same warning on a thread with no subscriber can hide the warning from this one.

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::World;
use phi_render::{AmbientOcclusion, FrameDesc, Msaa, RenderAssets, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::GameMaterialLoader;
use std::{sync::Arc, time::Duration};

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
    let mut frame = FrameDesc::extract(&World::new());
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    frame.post.bloom_enabled = false;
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
        renderer.render_to_rgba8(&frame, None).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
    });
    let output = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    assert_eq!(
        output.matches("assets/edge.wesl reads depth").count(),
        1,
        "{output}"
    );
}
