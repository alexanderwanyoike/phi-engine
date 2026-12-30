//! The state of a file together with the assets that it links, at each depth.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use phi_asset::{
    AssetDependencies, AssetError, AssetKind, AssetLoader, AssetPath, AssetServer, DependencyBytes,
    FileReader, LoadContext, LoadState, MemoryReader, ReadResult,
};

/// A memory disk that keeps the reads of closed paths until the test opens them.
#[derive(Clone, Default)]
struct GateReader {
    files: MemoryReader,
    closed: Rc<RefCell<BTreeSet<AssetPath>>>,
    waiting: Rc<RefCell<Vec<AssetPath>>>,
}

impl GateReader {
    fn close(&self, path: &str) {
        self.closed.borrow_mut().insert(asset(path));
    }

    fn open(&self, path: &str) {
        self.closed.borrow_mut().remove(&asset(path));
    }
}

impl FileReader for GateReader {
    fn start(&mut self, path: &AssetPath) {
        if self.closed.borrow().contains(path) {
            self.waiting.borrow_mut().push(path.clone());
        } else {
            self.files.start(path);
        }
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        let waiting = std::mem::take(&mut *self.waiting.borrow_mut());
        for path in waiting {
            self.start(&path);
        }
        self.files.poll()
    }
}

/// A material file has one linked path on each line. The text `bad` is not valid.
struct LinksLoader;

impl AssetLoader for LinksLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["mat"]
    }

    fn discover_dependencies(
        &self,
        bytes: &[u8],
        path: &AssetPath,
    ) -> Result<AssetDependencies, AssetError> {
        let text = std::str::from_utf8(bytes).unwrap();
        if text == "bad" {
            return Err(AssetError::Parse {
                path: path.to_string(),
                kind: AssetKind::Material,
                cause: "bad material".into(),
            });
        }
        Ok(AssetDependencies {
            bytes: Vec::new(),
            links: text.lines().map(asset).collect(),
        })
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

struct ImageLoader;

impl AssetLoader for ImageLoader {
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

const IMAGE: &str = "assets/images/spark.png";
const MISSING: &str = "assets/images/spark.png: the file is not in the project";

fn asset(path: &str) -> AssetPath {
    AssetPath::new(path).unwrap()
}

fn server(reader: &GateReader, files: &[(&str, &str)]) -> AssetServer {
    for (path, text) in files {
        reader.files.insert(path, text.as_bytes().to_vec()).unwrap();
    }
    let mut server = AssetServer::new(reader.clone());
    server.add_loader(LinksLoader);
    server.add_loader(ImageLoader);
    server
}

fn load_all(server: &mut AssetServer, paths: &[&str]) {
    for path in paths {
        server.load::<Vec<u8>>(path).unwrap();
    }
    for _ in 0..4 {
        server.poll();
    }
}

fn error_text(server: &AssetServer, path: &str) -> Option<String> {
    server
        .linked_load_error(&asset(path))
        .map(|error| error.to_string())
}

#[test]
fn a_missing_image_two_links_deep_gives_its_error_to_the_file() {
    let reader = GateReader::default();
    let mut server = server(
        &reader,
        &[
            ("assets/outer.mat", "assets/inner.mat"),
            ("assets/inner.mat", IMAGE),
        ],
    );
    load_all(&mut server, &["assets/outer.mat"]);

    assert_eq!(
        server.state(&asset("assets/outer.mat")),
        Some(&LoadState::Ready)
    );
    assert_eq!(
        error_text(&server, "assets/outer.mat").as_deref(),
        Some(MISSING)
    );
    assert!(matches!(
        server.linked_state(&asset("assets/outer.mat")),
        Some(LoadState::Failed(error)) if error.to_string() == MISSING
    ));
}

#[test]
fn a_good_save_of_the_image_clears_the_error_of_each_file_that_links_it() {
    let reader = GateReader::default();
    let mut server = server(
        &reader,
        &[("assets/first.mat", IMAGE), ("assets/second.mat", IMAGE)],
    );
    load_all(&mut server, &["assets/first.mat", "assets/second.mat"]);
    for file in ["assets/first.mat", "assets/second.mat"] {
        assert_eq!(error_text(&server, file).as_deref(), Some(MISSING));
    }

    reader.files.insert(IMAGE, vec![1, 2, 3]).unwrap();
    server.reload(asset(IMAGE).file());
    load_all(&mut server, &[]);

    for file in ["assets/first.mat", "assets/second.mat"] {
        assert_eq!(error_text(&server, file), None);
        assert_eq!(server.linked_state(&asset(file)), Some(LoadState::Ready));
    }
}

#[test]
fn a_ready_file_is_loading_while_a_link_loads() {
    let reader = GateReader::default();
    reader.close(IMAGE);
    reader.files.insert(IMAGE, vec![1]).unwrap();
    let mut server = server(&reader, &[("assets/material.mat", IMAGE)]);
    load_all(&mut server, &["assets/material.mat"]);

    assert_eq!(
        server.state(&asset("assets/material.mat")),
        Some(&LoadState::Ready)
    );
    assert_eq!(
        server.linked_state(&asset("assets/material.mat")),
        Some(LoadState::Loading)
    );

    reader.open(IMAGE);
    load_all(&mut server, &[]);
    assert_eq!(
        server.linked_state(&asset("assets/material.mat")),
        Some(LoadState::Ready)
    );
}

#[test]
fn the_error_of_the_file_comes_before_the_error_of_a_link() {
    let reader = GateReader::default();
    let mut server = server(&reader, &[("assets/material.mat", IMAGE)]);
    load_all(&mut server, &["assets/material.mat"]);

    reader
        .files
        .insert("assets/material.mat", b"bad".to_vec())
        .unwrap();
    server.reload(asset("assets/material.mat").file());
    load_all(&mut server, &[]);

    assert_eq!(
        error_text(&server, "assets/material.mat").as_deref(),
        Some("assets/material.mat: the file is not a valid Material: bad material")
    );
}

#[test]
fn files_that_link_each_other_give_the_error_of_their_image_once() {
    let reader = GateReader::default();
    let mut server = server(
        &reader,
        &[
            ("assets/first.mat", "assets/second.mat"),
            ("assets/second.mat", &format!("assets/first.mat\n{IMAGE}")),
        ],
    );
    load_all(&mut server, &["assets/first.mat"]);

    for file in ["assets/first.mat", "assets/second.mat"] {
        assert_eq!(error_text(&server, file).as_deref(), Some(MISSING));
    }
}
