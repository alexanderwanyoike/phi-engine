//! Tests that `playtest.step` counts only frames that the game runs, also during a held load.

use std::path::Path;
use std::time::{Duration, Instant};

use phi_asset::{
    sync_loading_pause, AssetError, AssetLoader, AssetPath, AssetPlugin, AssetServer,
    DependencyBytes, FileReader, LoadContext, ReadResult,
};
use phi_core::{App, Time};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::json;

const IMAGE: &str = "assets/images/slow.png";

/// Gives each file only after a fixed wall-clock time, as a slow disk does.
struct SlowReader {
    ready_at: Instant,
    pending: Vec<AssetPath>,
}

impl FileReader for SlowReader {
    fn start(&mut self, path: &AssetPath) {
        self.pending.push(path.clone());
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        if Instant::now() < self.ready_at {
            return Vec::new();
        }
        self.pending
            .drain(..)
            .map(|path| (path, Ok(vec![1])))
            .collect()
    }

    fn wait(&mut self, timeout: Duration) {
        let left = self.ready_at.saturating_duration_since(Instant::now());
        std::thread::sleep(left.min(timeout));
    }
}

struct BytesLoader;

impl AssetLoader for BytesLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["png"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        context.set_asset(bytes.to_vec());
        Ok(())
    }
}

#[test]
fn steps_wait_for_a_held_load_before_they_count_frames() {
    let mut server = AssetServer::new(SlowReader {
        ready_at: Instant::now() + Duration::from_millis(200),
        pending: Vec::new(),
    });
    server.add_loader(BytesLoader);
    let mut app = App::new();
    app.insert_resource(server).add_plugin(AssetPlugin);
    app.startup();
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .hold([AssetPath::new(IMAGE).unwrap()]);
    sync_loading_pause(&mut app.world);
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let mut rpc = RpcDispatcher::new(64, 64, folder);

    let result = rpc
        .dispatch(&mut app, "playtest.step", json!({ "count": 6 }))
        .unwrap();

    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.paused, None);
    assert!(
        (time.elapsed - 0.1).abs() < 1e-6,
        "6 frames of 1/60 s ran {} s of game time",
        time.elapsed
    );
    assert_eq!(result["stepped"], json!(6));
}
