use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_render::RenderLevel;
use phi_scene::{CubeMap, CubeMapLoader, Environment, SkyLightFile};

use super::{FileSkyLight, SkyLight};
use crate::{engine_shaders::EngineShaders, gpu, RenderCaps};

#[path = "../../../phi_scene/tests/cube_map_fixture/mod.rs"]
mod cube_map_fixture;
#[path = "../../tests/support/log_lines.rs"]
mod log_lines;

const DIFFUSE: &str = "assets/sky/small-diffuse.ktx2";
const SPECULAR: &str = "assets/sky/large-specular.ktx2";

#[test]
fn a_cube_wider_than_the_device_limit_logs_its_file_once_and_keeps_the_drawn_cubes() {
    let reader = MemoryReader::default();
    let faces = [[0.5; 4]; 6];
    let diffuse = cube_map_fixture::Ktx2::cube(4, &[faces]);
    reader.insert(DIFFUSE, diffuse.bytes()).unwrap();
    let specular = cube_map_fixture::Ktx2::cube(128, &[faces]);
    reader.insert(SPECULAR, specular.bytes()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(CubeMapLoader);
    let file = SkyLightFile {
        diffuse: server.load::<CubeMap>(DIFFUSE).unwrap(),
        specular: server.load::<CubeMap>(SPECULAR).unwrap(),
    };
    server
        .wait_ready(
            &[DIFFUSE, SPECULAR].map(|path| AssetPath::new(path).unwrap()),
            Duration::from_secs(2),
        )
        .unwrap();
    let cubes = server.assets::<CubeMap>();

    let adapter = gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("headless GPU adapter");
    let level = RenderLevel::Standard;
    let mut caps = RenderCaps::from_adapter(adapter, Some(level)).unwrap();
    // The drawn cubes of Standard are 64 texels wide, so they still fit.
    caps.limits.max_texture_dimension_2d = 64;
    let (device, queue) = pollster::block_on(
        adapter.request_device(&gpu::device_descriptor("sky_file_limit_test", &caps)),
    )
    .unwrap();
    let shaders = EngineShaders::for_level(level).unwrap();
    let mut sky = SkyLight::new(&device, level, shaders.sky_cube_filter, shaders.sky);
    let sun = phi_render::FrameDesc::extract(&phi_core::World::new()).sun;
    let environment = Environment {
        sky_light_intensity: 1.0,
        ..Default::default()
    };

    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let lines = log_lines::log_lines(|| {
        for _ in 0..3 {
            sky.prepare(
                &device,
                &queue,
                &environment,
                &sun,
                None,
                Some(FileSkyLight {
                    file: &file,
                    cubes: &cubes,
                }),
            );
        }
    });

    assert!(pollster::block_on(scope.pop()).is_none());
    assert!(sky.file.is_none());
    assert_eq!(sky.binding_version(), 1);
    let errors: Vec<_> = lines.iter().filter(|line| line.contains("ERROR")).collect();
    assert_eq!(errors.len(), 1, "{lines:#?}");
    assert!(
        errors[0].contains(&format!(
            "{SPECULAR}: the cube is 128 texels wide, but this GPU takes at most 64"
        )),
        "{errors:?}"
    );
}
