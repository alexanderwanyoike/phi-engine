use phi_asset::{Assets, Handle};
use phi_scene::{CubeMap, SkyLightFile};
use wgpu::util::DeviceExt;

/// The handles and asset versions of the two cubes of a sky light file.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct FileKey {
    file: SkyLightFile<Handle<CubeMap>>,
    versions: [Option<u32>; 2],
}

/// The two cubes of a sky light file on the GPU.
pub(super) struct FileCubes {
    pub(super) diffuse: wgpu::TextureView,
    pub(super) specular: wgpu::TextureView,
    pub(super) last_mip: u32,
}

impl FileCubes {
    /// The key of `file` when both cubes have loaded.
    pub(super) fn key(
        file: &SkyLightFile<Handle<CubeMap>>,
        cubes: &Assets<CubeMap>,
    ) -> Option<FileKey> {
        cubes.get(file.diffuse)?;
        cubes.get(file.specular)?;
        Some(FileKey {
            file: *file,
            versions: [cubes.version(file.diffuse), cubes.version(file.specular)],
        })
    }

    /// Gives `None` when a cube has not loaded or is too wide for the device, and logs the file
    /// of a cube that is too wide.
    pub(super) fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        key: FileKey,
        cubes: &Assets<CubeMap>,
    ) -> Option<Self> {
        let diffuse = cubes.get(key.file.diffuse)?;
        let specular = cubes.get(key.file.specular)?;
        let limit = device.limits().max_texture_dimension_2d;
        if let Some(cube) = [diffuse, specular]
            .into_iter()
            .find(|cube| cube.size() > limit)
        {
            tracing::error!(
                "{}: the cube is {} texels wide, but this GPU takes at most {limit}. Export a \
                 smaller cube. The drawn sky light cubes light the scene.",
                cube.path(),
                cube.size()
            );
            return None;
        }
        Some(Self {
            diffuse: upload_cube(device, queue, diffuse),
            specular: upload_cube(device, queue, specular),
            last_mip: specular.levels().len().saturating_sub(1) as u32,
        })
    }
}

fn upload_cube(device: &wgpu::Device, queue: &wgpu::Queue, cube: &CubeMap) -> wgpu::TextureView {
    let texture = device.create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
            label: Some("phi_sky_light_file"),
            size: wgpu::Extent3d {
                width: cube.size(),
                height: cube.size(),
                depth_or_array_layers: 6,
            },
            mip_level_count: cube.levels().len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        },
        // KTX2 keeps each level with its six faces, which is the mip-major order.
        wgpu::util::TextureDataOrder::MipMajor,
        &cube.levels().concat(),
    );
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::Cube),
        ..Default::default()
    })
}
