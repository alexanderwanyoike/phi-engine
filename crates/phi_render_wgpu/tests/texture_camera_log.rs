use std::sync::{Arc, Mutex};

use phi_core::{Transform3D, Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{ClipPlane, RenderTextureSize, RenderTextures, TextureCamera3D};

struct Log(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn skip_messages_are_once_per_camera_and_reason() {
    let mut world = World::new();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(32, 32))].into())
            .unwrap();
    let target = textures.get("view").unwrap().0;
    world.insert_resource(textures);
    let mut camera = TextureCamera3D::new(target);
    let first = world.spawn();
    let other = world.spawn();
    world.insert_component(first, camera);
    world.insert_component(other, camera);
    let mut renderer =
        HeadlessRenderer::new_with_level(32, 32, Some(RenderLevel::Standard)).unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let output = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let mut draw = |world: &World| {
            for _ in 0..2 {
                renderer
                    .render_to_rgba8(&FrameDesc::extract(world), None)
                    .unwrap();
            }
        };
        draw(&world);
        world.insert_component(first, Transform3D::default());
        camera.near = -1.0;
        world.insert_component(first, camera);
        draw(&world);
        camera.near = 0.1;
        for point in [Vec3::Z, Vec3::NEG_Z * 300.0] {
            camera.clip_plane = Some(ClipPlane {
                point,
                normal: Vec3::NEG_Z,
            });
            world.insert_component(first, camera);
            draw(&world);
        }
    });
    let output = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    let lines: Vec<_> = output
        .lines()
        .filter(|line| line.contains("Skip texture camera"))
        .collect();
    for (reason, level, count) in [
        ("transform3d", "WARN", 2),
        ("clipping distances", "WARN", 1),
        ("clipped side", "DEBUG", 1),
        ("outside the view", "WARN", 1),
    ] {
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.contains(reason) && line.contains(level))
                .count(),
            count,
            "{lines:?}"
        );
    }
    assert_eq!(lines.len(), 5, "{lines:?}");
}
