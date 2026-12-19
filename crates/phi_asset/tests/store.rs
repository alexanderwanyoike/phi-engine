use phi_asset::{AssetServer, MemoryReader};

#[test]
fn second_load_of_a_path_returns_the_same_handle() {
    let mut server = AssetServer::new(MemoryReader::default());
    let first = server.load::<Vec<u8>>("assets/images/test.png").unwrap();
    let second = server.load::<Vec<u8>>("assets/images/test.png").unwrap();
    assert_eq!(first, second);
}

use phi_asset::{
    AssetDependencies, AssetError, AssetLoader, AssetPath, DependencyBytes, LoadContext, LoadState,
};

struct ImageLoader;

impl AssetLoader for ImageLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["png"]
    }

    fn dependencies(&self, bytes: &[u8], _path: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        Ok(if bytes == b"dependency" {
            vec![AssetPath::new("assets/images/color.bin").unwrap()]
        } else {
            vec![]
        })
    }

    fn discover_dependencies(
        &self,
        bytes: &[u8],
        path: &AssetPath,
    ) -> Result<AssetDependencies, AssetError> {
        let links = if bytes == b"invalid link" {
            vec![AssetPath::new("assets/images/color.txt").unwrap()]
        } else {
            vec![]
        };
        Ok(AssetDependencies {
            bytes: self.dependencies(bytes, path)?,
            links,
        })
    }

    fn load(
        &self,
        bytes: &[u8],
        dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        if bytes.is_empty() {
            return Err(AssetError::Parse {
                path: context.path().to_string(),
                kind: phi_asset::AssetKind::Image,
                cause: "empty image".into(),
            });
        }
        let data = dependencies.values().next().map_or(bytes, Vec::as_slice);
        context.set_asset(data.to_vec());
        context.add_label("Size", data.len()).unwrap();
        Ok(())
    }
}

fn server() -> (AssetServer, MemoryReader) {
    let reader = MemoryReader::default();
    let mut server = AssetServer::new(reader.clone());
    server.add_loader(ImageLoader);
    (server, reader)
}

const IMAGE: &str = "assets/images/test.png";

#[test]
fn loads_data_and_label_with_a_shared_identity() {
    let (mut server, reader) = server();
    reader.insert(IMAGE, vec![1, 2, 3]).unwrap();
    let first = server.load::<Vec<u8>>(IMAGE).unwrap();
    let size = server.load::<usize>(&format!("{IMAGE}#Size")).unwrap();
    assert_eq!(
        server.state(&AssetPath::new(IMAGE).unwrap()),
        Some(&LoadState::Loading)
    );
    server.poll();
    assert_eq!(
        server.state(&AssetPath::new(IMAGE).unwrap()),
        Some(&LoadState::Ready)
    );
    assert_eq!(server.load::<Vec<u8>>(IMAGE).unwrap(), first);
    assert_eq!(server.path(first).unwrap().to_string(), IMAGE);
    assert_eq!(
        server.assets::<Vec<u8>>().get(first).unwrap().as_slice(),
        &[1, 2, 3]
    );
    assert_eq!(**server.assets::<usize>().get(size).unwrap(), 3);
}

#[test]
fn dependencies_arrive_before_the_asset_becomes_ready() {
    let (mut server, reader) = server();
    reader.insert(IMAGE, b"dependency".to_vec()).unwrap();
    reader
        .insert("assets/images/color.bin", vec![8, 9])
        .unwrap();
    let handle = server.load::<Vec<u8>>(IMAGE).unwrap();
    server.poll();
    server.poll();
    assert_eq!(
        server.assets::<Vec<u8>>().get(handle).unwrap().as_slice(),
        &[8, 9]
    );
}

#[test]
fn bad_paths_and_missing_data_have_errors() {
    let (mut server, _) = server();
    for path in [
        "images/test.png",
        "assets/../test.png",
        "/assets/test.png",
        "assets/track.mp3",
    ] {
        assert!(server.load::<Vec<u8>>(path).is_err(), "{path}");
    }
    server.load::<Vec<u8>>(IMAGE).unwrap();
    server.poll();
    assert!(
        matches!(server.state(&AssetPath::new(IMAGE).unwrap()), Some(LoadState::Failed(AssetError::Missing { path })) if path == IMAGE)
    );
}

#[test]
fn a_held_load_ends_on_failure() {
    let (mut server, _) = server();
    server.hold([AssetPath::new(IMAGE).unwrap()]);
    assert!(server.is_holding());
    server.poll();
    assert!(!server.is_holding());
}

#[test]
fn an_asset_can_reload_after_a_link_is_rejected() {
    let (mut server, reader) = server();
    let path = AssetPath::new(IMAGE).unwrap();
    reader.insert(IMAGE, b"invalid link".to_vec()).unwrap();
    let handle = server.load::<Vec<u8>>(IMAGE).unwrap();
    server.poll();
    assert!(matches!(
        server.state(&path),
        Some(LoadState::Failed(AssetError::InvalidOutput { .. }))
    ));

    reader.insert(IMAGE, vec![1, 2, 3]).unwrap();
    server.reload(path.file());
    server.poll();
    assert_eq!(server.state(&path), Some(&LoadState::Ready));
    assert_eq!(
        server.assets::<Vec<u8>>().get(handle).unwrap().as_slice(),
        &[1, 2, 3]
    );
}

#[test]
fn reload_keeps_the_handle_and_old_data_if_it_fails() {
    let (mut server, reader) = server();
    reader.insert(IMAGE, vec![1]).unwrap();
    let handle = server.load::<Vec<u8>>(IMAGE).unwrap();
    server.poll();
    let first = server.assets::<Vec<u8>>();
    reader.insert(IMAGE, vec![2]).unwrap();
    server.reload(AssetPath::new(IMAGE).unwrap().file());
    server.poll();
    let second = server.assets::<Vec<u8>>();
    assert_eq!(
        second.version(handle),
        Some(first.version(handle).unwrap() + 1)
    );
    assert_eq!(first.get(handle).unwrap().as_slice(), &[1]);
    assert_eq!(second.get(handle).unwrap().as_slice(), &[2]);
    reader.insert(IMAGE, vec![]).unwrap();
    server.reload(AssetPath::new(IMAGE).unwrap().file());
    server.poll();
    let third = server.assets::<Vec<u8>>();
    assert_eq!(third.version(handle), second.version(handle));
    assert_eq!(third.get(handle).unwrap().as_slice(), &[2]);
    assert!(matches!(
        server.state(&AssetPath::new(IMAGE).unwrap()),
        Some(LoadState::Failed(_))
    ));
}

#[test]
fn label_ids_are_assigned_in_path_order_within_a_poll() {
    let (mut server, reader) = server();
    let a = "assets/images/a.png";
    let z = "assets/images/z.png";
    reader.insert(a, vec![1]).unwrap();
    reader.insert(z, vec![2]).unwrap();
    server.load::<Vec<u8>>(z).unwrap();
    server.load::<Vec<u8>>(a).unwrap();
    server.poll();
    let a_size = server.load::<usize>(&format!("{a}#Size")).unwrap();
    let z_size = server.load::<usize>(&format!("{z}#Size")).unwrap();
    assert!(a_size < z_size);
}

#[test]
fn reports_the_available_labels() {
    let (mut server, reader) = server();
    reader.insert(IMAGE, vec![1]).unwrap();
    let missing = AssetPath::new(&format!("{IMAGE}#Other")).unwrap();
    server.load::<usize>(&missing.to_string()).unwrap();
    server.poll();
    let Some(LoadState::Failed(AssetError::UnknownLabel { known, .. })) = server.state(&missing)
    else {
        panic!("unknown label did not fail");
    };
    assert_eq!(known, "Size");
}

#[test]
fn preupdate_polls_before_scene_systems() {
    use phi_asset::AssetPlugin;
    use phi_core::{App, Stage};
    let (mut server, reader) = server();
    reader.insert(IMAGE, vec![3]).unwrap();
    let handle = server.load::<Vec<u8>>(IMAGE).unwrap();
    let mut app = App::new();
    app.insert_resource(server)
        .add_plugin(AssetPlugin)
        .add_system(Stage::PreUpdate, move |world| {
            let server = world.get_resource::<AssetServer>().unwrap();
            assert_eq!(
                server.assets::<Vec<u8>>().get(handle).unwrap().as_slice(),
                &[3]
            );
        });
    app.tick(0.0);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn directory_reader_loads_a_real_file_without_a_game_tick() {
    use phi_asset::DirReader;
    use std::time::Duration;
    let root = std::env::temp_dir().join(format!("phi-asset-test-{}", std::process::id()));
    let path = root.join(IMAGE);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, [7, 9]).unwrap();
    let reader = DirReader::new(&root).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    let handle = server.load::<Vec<u8>>(IMAGE).unwrap();
    server
        .wait_ready(&[AssetPath::new(IMAGE).unwrap()], Duration::from_secs(5))
        .unwrap();
    assert_eq!(
        server.assets::<Vec<u8>>().get(handle).unwrap().as_slice(),
        &[7, 9]
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_incorrect_label_type_does_not_prevent_other_parts_from_loading() {
    let (mut server, reader) = server();
    reader.insert(IMAGE, vec![1]).unwrap();
    let main = server.load::<Vec<u8>>(IMAGE).unwrap();
    let wrong = server.load::<String>(&format!("{IMAGE}#Size")).unwrap();
    server.poll();
    assert_eq!(
        server.assets::<Vec<u8>>().get(main).unwrap().as_slice(),
        &[1]
    );
    assert!(server.assets::<String>().get(wrong).is_none());
    let correct = server.load::<usize>(&format!("{IMAGE}#Size")).unwrap();
    assert_eq!(**server.assets::<usize>().get(correct).unwrap(), 1);
}

#[test]
fn a_second_load_does_not_read_the_file_again() {
    use phi_asset::{FileReader, ReadResult};
    use std::cell::Cell;
    use std::rc::Rc;

    struct CountReads {
        memory: MemoryReader,
        count: Rc<Cell<u32>>,
    }
    impl FileReader for CountReads {
        fn start(&mut self, path: &AssetPath) {
            self.count.set(self.count.get() + 1);
            self.memory.start(path);
        }
        fn poll(&mut self) -> Vec<ReadResult> {
            self.memory.poll()
        }
    }

    let memory = MemoryReader::default();
    memory.insert(IMAGE, vec![1]).unwrap();
    let count = Rc::new(Cell::new(0));
    let mut server = AssetServer::new(CountReads {
        memory,
        count: count.clone(),
    });
    server.add_loader(ImageLoader);
    let first = server.load::<Vec<u8>>(IMAGE).unwrap();
    let second = server.load::<Vec<u8>>(IMAGE).unwrap();
    let label = server.load::<usize>(&format!("{IMAGE}#Size")).unwrap();
    server.poll();
    assert_eq!(count.get(), 1);
    assert_eq!(first, second);
    assert_eq!(
        server.load::<usize>(&format!("{IMAGE}#Size")).unwrap(),
        label
    );
    assert_eq!(count.get(), 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn wait_ready_waits_for_other_assets_after_a_failure() {
    let (mut server, reader) = server();
    let missing = AssetPath::new("assets/images/missing.png").unwrap();
    let pending = AssetPath::new(IMAGE).unwrap();
    reader.insert(IMAGE, b"dependency".to_vec()).unwrap();
    reader.insert("assets/images/color.bin", vec![1]).unwrap();
    server.hold([missing.clone(), pending.clone()]);

    let result = server.wait_ready(
        &[missing, pending.clone()],
        std::time::Duration::from_secs(1),
    );
    assert!(matches!(result, Err(phi_asset::WaitError::Failed(_))));
    assert_eq!(server.state(&pending), Some(&LoadState::Ready));
    assert!(!server.is_holding());
}

#[test]
fn a_pending_wrong_type_does_not_change_the_path_or_block_a_correct_request() {
    let (mut server, reader) = server();
    reader.insert(IMAGE, vec![1]).unwrap();
    let path = AssetPath::new(IMAGE).unwrap();
    let wrong = server.load::<String>(IMAGE).unwrap();
    let correct = server.load::<Vec<u8>>(IMAGE).unwrap();
    assert_eq!(wrong.id(), correct.id());
    server.poll();
    assert_eq!(server.path(wrong), Some(&path));
    assert_eq!(server.path(correct), Some(&path));
    assert_eq!(server.handle_state(correct), Some(LoadState::Ready));
    assert!(matches!(
        server.handle_state(wrong),
        Some(LoadState::Failed(AssetError::WrongType { .. }))
    ));
    assert!(matches!(
        server.load_error(wrong),
        Some(AssetError::WrongType { .. })
    ));
    assert_eq!(server.load_error(correct), None);
    assert!(server.assets::<String>().get(wrong).is_none());
    assert_eq!(
        server.assets::<Vec<u8>>().get(correct).unwrap().as_slice(),
        &[1]
    );
    assert!(server.load::<String>(IMAGE).is_err());
}

#[test]
fn a_batch_with_the_source_and_its_dependency_reloads_each_handle_once() {
    use phi_asset::ProjectPath;

    let (mut server, reader) = server();
    reader.insert(IMAGE, b"dependency".to_vec()).unwrap();
    reader.insert("assets/images/color.bin", vec![1]).unwrap();
    let image = server.load::<Vec<u8>>(IMAGE).unwrap();
    let label = server.load::<usize>(&format!("{IMAGE}#Size")).unwrap();
    server.poll();
    server.poll();
    let before_image = server.assets::<Vec<u8>>().version(image).unwrap();
    let before_label = server.assets::<usize>().version(label).unwrap();

    reader
        .insert("assets/images/color.bin", vec![2, 3])
        .unwrap();
    let files = [
        ProjectPath::new(IMAGE).unwrap(),
        ProjectPath::new("assets/images/color.bin").unwrap(),
        ProjectPath::new("assets/images").unwrap(),
    ];
    server.reload_changed(&files);
    for _ in 0..4 {
        server.poll();
    }

    let images = server.assets::<Vec<u8>>();
    let labels = server.assets::<usize>();
    assert_eq!(images.version(image), Some(before_image + 1));
    assert_eq!(labels.version(label), Some(before_label + 1));
    assert_eq!(images.get(image).unwrap().as_slice(), &[2, 3]);
    assert_eq!(**labels.get(label).unwrap(), 2);
}

#[test]
fn revisions_follow_load_failure_retry_and_server_replacement() {
    let (mut assets, reader) = server();
    let path = AssetPath::new("assets/images/test.png").unwrap();
    let empty = assets.revision();
    assets.hold([path.clone()]);
    let loading = assets.revision();
    assert!(loading > empty);
    assets.poll();
    assert!(matches!(assets.state(&path), Some(LoadState::Failed(_))));
    let failed = assets.revision();
    assert!(failed > loading);
    reader.insert(&path.to_string(), vec![42]).unwrap();
    assets.reload(path.file());
    let retry = assets.revision();
    assert!(retry > failed);
    assets.poll();
    assert_eq!(assets.state(&path), Some(&LoadState::Ready));
    let ready = assets.revision();
    assert!(ready > retry);
    assets.poll();
    assets.load::<Vec<u8>>(&path.to_string()).unwrap();
    assert_eq!(assets.revision(), ready);
    assert!(AssetServer::default().revision() > ready);
}

#[test]
fn a_refused_worker_job_advances_the_revision_after_loading() {
    use phi_asset::{FileReader, ReadError, ReadResult};

    struct RefuseJob(MemoryReader);

    impl FileReader for RefuseJob {
        fn start(&mut self, path: &AssetPath) {
            self.0.start(path);
        }

        fn poll(&mut self) -> Vec<ReadResult> {
            self.0.poll()
        }

        fn run(&mut self, _job: Box<dyn FnOnce() + Send>) -> Result<(), ReadError> {
            Err(ReadError::Io("worker stopped".to_owned()))
        }
    }

    let reader = MemoryReader::default();
    reader.insert(IMAGE, vec![1]).unwrap();
    let mut server = AssetServer::new(RefuseJob(reader));
    server.add_loader(ImageLoader);
    let image = server.load::<Vec<u8>>(IMAGE).unwrap();
    assert_eq!(server.handle_state(image), Some(LoadState::Loading));
    let loading = server.revision();
    server.poll();
    assert!(matches!(
        server.handle_state(image),
        Some(LoadState::Failed(AssetError::Read { .. }))
    ));
    assert!(server.revision() > loading);
}

#[test]
fn get_gives_the_ready_value_of_a_handle() {
    let (mut server, reader) = server();
    reader.insert(IMAGE, vec![1, 2, 3]).unwrap();
    let image = server.load::<Vec<u8>>(IMAGE).unwrap();
    assert!(server.get(image).is_none());
    server.poll();
    assert_eq!(server.get(image).unwrap().as_slice(), &[1, 2, 3]);
}
