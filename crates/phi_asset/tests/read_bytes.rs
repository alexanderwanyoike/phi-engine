use phi_asset::{
    AssetError, AssetLoader, AssetPath, AssetServer, DependencyBytes, LoadContext, MemoryReader,
};

const MUSIC: &str = "assets/sounds/music.ogg";
const INTRO: &str = "assets/sounds/intro.ogg";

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
