#[path = "gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "gltf_fixture/animation.rs"]
mod fixture;
#[path = "gltf_fixture/glb.rs"]
mod glb;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_scene::{inspect_gltf, GltfLoader, Model};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn duplicate_named_or_generated_clips_give_load_and_inspection_warnings() {
    const FILE: &str = "assets/models/duplicate.glb";
    let (mut root, mut bin) = clip_only::clip_only();
    for name in [Some("Animation1"), None, Some("Move"), Some("Move")] {
        let clip = fixture::add_animation(&mut root, name);
        fixture::add_track(
            &mut root,
            &mut bin,
            clip,
            fixture::Track {
                node: 0,
                property: "translation",
                interpolation: "LINEAR",
                times: &[0.0, 1.0],
                values: &[[0.0; 3], [0.0; 3]],
            },
        );
    }
    let bytes = glb::glb(root, bin);
    let report = inspect_gltf(&bytes, FILE).unwrap();
    let reader = MemoryReader::default();
    reader.insert(FILE, bytes).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let model = server.load::<Model>(FILE).unwrap();
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, || server.poll());
    assert_eq!(server.handle_state(model), Some(LoadState::Ready));
    let log = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    for expected in [
        "Animation0 and Animation1 have the same clip name Animation1.",
        "Animation2 and Animation3 have the same clip name Move.",
    ] {
        assert_eq!(log.matches(expected).count(), 1, "{log}");
        assert!(
            report
                .warnings
                .iter()
                .any(|warning| warning.contains(expected)),
            "{:?}",
            report.warnings
        );
    }
    assert_eq!(report.clips.len(), 4);
}
