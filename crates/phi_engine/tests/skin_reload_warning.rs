// This test has its own binary. tracing keeps the interest of a log line for all threads.
// Another test that reaches the same warning on a thread with no subscriber can hide the warning from this test.

#[path = "skin_reload_fixture/mod.rs"]
mod fixture;

use fixture::{mesh, placed, reload, FILE};
use phi_render::FrameDesc;
use phi_scene::spawn_model;
use serde_json::json;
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
fn a_changed_skin_binding_needs_a_new_scene_placement() {
    for joints in [json!([1, 3]), json!([3, 1, 2])] {
        let (root, bin) = mesh::skinned_mesh();
        let (mut world, reader, instance) = placed(&root, &bin);
        assert_eq!(FrameDesc::extract(&world).meshes.len(), 1);

        let mut changed = root;
        changed["skins"][0]["joints"] = joints;
        changed["skins"][0]
            .as_object_mut()
            .unwrap()
            .remove("inverseBindMatrices");
        reload(&mut world, &reader, changed, bin);

        let buffer = Arc::new(Mutex::new(Vec::new()));
        let output = buffer.clone();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_writer(move || Log(output.clone()))
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            for _ in 0..3 {
                let frame = FrameDesc::extract(&world);
                assert!(frame.meshes.is_empty());
                assert!(frame.joint_matrices.is_empty());
            }
        });
        let log = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
        assert_eq!(log.matches("next scene load").count(), 1, "{log}");
        assert!(log.contains(FILE), "{log}");

        spawn_model(&mut world, &instance, None).unwrap();
        let frame = FrameDesc::extract(&world);
        assert_eq!(frame.meshes.len(), 1);
    }
}
