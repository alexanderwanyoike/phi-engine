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

const SPECULAR: &str = "assets/sky/storm-specular.ktx2";
const NEEDS_CUBE: &str = "assets/sky/storm-diffuse.ktx2: needs a cube with R16G16B16A16_SFLOAT. \
                          Export it with -targetFormat R16G16B16A16_SFLOAT.";

fn load_error(path: &str, file: &Ktx2) -> String {
    match load_cube(path, file) {
        Ok(_) => panic!("{path} must not load"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_file_with_one_face_is_not_a_cube() {
    let mut file = Ktx2::cube(4, &[FACES]);
    file.face_count = 1;
    file.levels[0].truncate(16 * 8);
    assert_eq!(load_error(DIFFUSE, &file), NEEDS_CUBE);
}

#[test]
fn a_cube_array_is_not_one_cube() {
    let mut file = Ktx2::cube(4, &[FACES]);
    file.layer_count = 2;
    file.levels[0] = file.levels[0].repeat(2);
    assert_eq!(load_error(DIFFUSE, &file), NEEDS_CUBE);
}

#[test]
fn a_cube_with_eight_bit_texels_has_the_wrong_format() {
    let mut file = Ktx2::cube(4, &[FACES]);
    file.format = ktx2::Format::R8G8B8A8_UNORM;
    file.levels[0].truncate(6 * 16 * 4);
    assert_eq!(load_error(DIFFUSE, &file), NEEDS_CUBE);
}

#[test]
fn a_cube_with_more_mip_levels_than_its_size_has_is_not_a_valid_cube() {
    // A 4 by 4 cube has three levels: 4, 2 and 1.
    let file = Ktx2::cube(4, &[FACES; 4]);
    assert_eq!(load_error(DIFFUSE, &file), NEEDS_CUBE);
}

#[test]
fn a_cube_with_depth_is_not_a_cube() {
    let mut file = Ktx2::cube(4, &[FACES]);
    file.pixel_depth = 4;
    assert_eq!(load_error(DIFFUSE, &file), NEEDS_CUBE);
}

#[test]
fn a_file_with_no_width_or_no_faces_is_not_a_cube() {
    let mut no_width = Ktx2::cube(4, &[FACES]);
    no_width.size = 0;
    let mut no_faces = Ktx2::cube(4, &[FACES]);
    no_faces.face_count = 0;
    for file in [no_width, no_faces] {
        assert_eq!(load_error(DIFFUSE, &file), NEEDS_CUBE);
    }
}

#[test]
fn a_supercompressed_cube_names_the_files_that_phi_reads() {
    let mut file = Ktx2::cube(4, &[FACES]);
    file.supercompression_scheme = Some(ktx2::SupercompressionScheme::Zstandard);
    assert_eq!(
        load_error(SPECULAR, &file),
        "assets/sky/storm-specular.ktx2: Phi reads KTX2 files with no supercompression. The glTF \
         IBL Sampler writes such files."
    );
}

#[test]
fn a_level_with_too_few_bytes_gives_the_level_and_its_size() {
    let mut file = Ktx2::cube(4, &[FACES, FACES]);
    file.levels[1].truncate(8);
    assert_eq!(
        load_error(DIFFUSE, &file),
        "assets/sky/storm-diffuse.ktx2: the file is not a valid CubeMap: level 1 has 8 bytes, but \
         six faces of 2 by 2 texels need 192"
    );
}

/// The cubes of the web fixture `tests/web/fixtures/sky-light-file`. Each face has one colour, so
/// the browser test can see which face lights each side of its spheres.
fn web_fixture_cubes() -> [(&'static str, Ktx2); 2] {
    const DARK: [f32; 4] = [0.1, 0.1, 0.1, 1.0];
    const GREEN: [f32; 4] = [0.0, 0.8, 0.0, 1.0];
    const YELLOW: [f32; 4] = [0.8, 0.8, 0.0, 1.0];
    const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
    let faces = [RED, BLUE, GREEN, DARK, BLACK, YELLOW];
    [
        ("light-diffuse.ktx2", Ktx2::cube(8, &[faces])),
        ("light-specular.ktx2", Ktx2::cube(8, &[faces; 4])),
    ]
}

#[test]
fn the_web_fixture_cubes_are_the_generated_cubes() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/web/fixtures/sky-light-file/assets/sky");
    for (name, cube) in web_fixture_cubes() {
        let path = folder.join(name);
        let file =
            std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert!(file == cube.bytes(), "{name} is not the generated cube");
    }
}
