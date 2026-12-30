use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use phi_asset::{
    AssetError, AssetLoader, AssetPath, AssetServer, DependencyBytes, FileReader, LoadContext,
    MemoryReader, ReadResult,
};

const MUSIC: &str = "assets/sounds/music.ogg";
const INTRO: &str = "assets/sounds/intro.ogg";

/// Gives each started file at the next poll, and keeps the address of the bytes it gave.
#[derive(Default)]
struct AddressReader {
    started: Vec<AssetPath>,
    given: Arc<AtomicUsize>,
}

impl FileReader for AddressReader {
    fn start(&mut self, path: &AssetPath) {
        self.started.push(path.clone());
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        self.started
            .drain(..)
            .map(|path| {
                let bytes = vec![7; 4096];
                self.given.store(bytes.as_ptr() as usize, Ordering::SeqCst);
                (path, Ok(bytes))
            })
            .collect()
    }
}

/// Keeps the address of the bytes that it loads.
struct AddressLoader {
    loaded: Arc<AtomicUsize>,
}

impl AssetLoader for AddressLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["ogg"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        self.loaded.store(bytes.as_ptr() as usize, Ordering::SeqCst);
        context.set_asset(bytes.len());
        Ok(())
    }
}

#[test]
fn a_file_with_no_dependents_reaches_its_loader_without_a_copy_of_its_bytes() {
    let reader = AddressReader::default();
    let given = Arc::clone(&reader.given);
    let loaded = Arc::new(AtomicUsize::new(0));
    let mut server = AssetServer::new(reader);
    server.add_loader(AddressLoader {
        loaded: Arc::clone(&loaded),
    });

    let handle = server.load::<usize>(MUSIC).unwrap();
    server.poll();

    assert_eq!(**server.assets::<usize>().get(handle).unwrap(), 4096);
    assert_eq!(
        loaded.load(Ordering::SeqCst),
        given.load(Ordering::SeqCst),
        "the loader got a copy of the bytes that the reader gave"
    );
}

/// Gives each file its own bytes, and after them the bytes of the file that it waits for.
struct ChainLoader;

impl AssetLoader for ChainLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["ogg"]
    }

    fn dependencies(&self, _: &[u8], path: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
        Ok(if path.file().as_str() == INTRO {
            vec![AssetPath::new(MUSIC).unwrap()]
        } else {
            vec![]
        })
    }

    fn load(
        &self,
        bytes: &[u8],
        dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let mut all = bytes.to_vec();
        all.extend(dependencies.values().flatten());
        context.set_asset(all);
        Ok(())
    }
}

#[test]
fn a_file_that_loads_while_another_file_waits_for_it_gives_its_bytes_to_both() {
    let reader = MemoryReader::default();
    reader.insert(INTRO, vec![1]).unwrap();
    reader.insert(MUSIC, vec![2, 3]).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(ChainLoader);

    let intro = server.load::<Vec<u8>>(INTRO).unwrap();
    server.poll();
    let music = server.load::<Vec<u8>>(MUSIC).unwrap();
    server.poll();
    server.poll();

    assert_eq!(
        server.assets::<Vec<u8>>().get(intro).unwrap().as_slice(),
        &[1, 2, 3]
    );
    assert_eq!(
        server.assets::<Vec<u8>>().get(music).unwrap().as_slice(),
        &[2, 3]
    );
}
