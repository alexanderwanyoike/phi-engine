//! Tests that `.ktx2` sky light cubes load through `ScenePlugin`.

use std::sync::Arc;
use std::time::Duration;

use phi_asset::{AssetError, AssetPath, AssetServer, MemoryReader, WaitError};
use phi_core::App;
use phi_scene::{CubeMap, ScenePlugin};

#[path = "cube_map_fixture/mod.rs"]
mod cube_map_fixture;
use cube_map_fixture::{half_texel, FaceColors, Ktx2};

const DIFFUSE: &str = "assets/sky/storm-diffuse.ktx2";

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const FACES: FaceColors = [RED, BLUE, RED, BLUE, RED, BLUE];

fn load_cube(path: &str, file: &Ktx2) -> Result<Arc<CubeMap>, AssetError> {
    let reader = MemoryReader::default();
    reader.insert(path, file.bytes()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<CubeMap>(path).unwrap();
    match server.wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2)) {
        Ok(()) => Ok(server.assets::<CubeMap>().get(handle).unwrap().clone()),
        Err(WaitError::Failed(error)) => Err(error),
        Err(error) => panic!("{path} did not load: {error}"),
    }
}

#[test]
fn a_small_half_float_cube_loads_with_its_mip_levels() {
    let cube = load_cube(DIFFUSE, &Ktx2::cube(4, &[FACES, FACES, FACES]))
        .unwrap_or_else(|error| panic!("the cube must load: {error}"));

    assert_eq!(cube.size(), 4);
    assert_eq!(cube.levels().len(), 3);
    for (mip, texels) in [16, 4, 1].into_iter().enumerate() {
        let level = &cube.levels()[mip];
        assert_eq!(level.len(), 6 * texels * 8, "level {mip}");
        // The second face is -X, and it starts after the texels of the first face.
        assert_eq!(&level[texels * 8..texels * 8 + 8], half_texel(BLUE));
    }
}
