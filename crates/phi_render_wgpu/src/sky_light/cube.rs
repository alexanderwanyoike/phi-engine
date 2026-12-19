use phi_core::Vec3;

pub(super) struct CubeFace {
    pub(super) direction: Vec3,
    pub(super) right: Vec3,
    pub(super) down: Vec3,
}

impl CubeFace {
    // Bevy 0.18.1, render/utils.wgsl, sample_cube_dir (MIT or Apache-2.0).
    pub(super) fn at(index: usize) -> Self {
        let (direction, right, down) = match index {
            0 => (Vec3::X, -Vec3::Z, -Vec3::Y),
            1 => (-Vec3::X, Vec3::Z, -Vec3::Y),
            2 => (Vec3::Y, Vec3::X, Vec3::Z),
            3 => (-Vec3::Y, Vec3::X, -Vec3::Z),
            4 => (Vec3::Z, Vec3::X, -Vec3::Y),
            5 => (-Vec3::Z, -Vec3::X, -Vec3::Y),
            _ => unreachable!("a cube has six faces"),
        };
        Self {
            direction,
            right,
            down,
        }
    }
}

pub(super) fn last_mip(size: u32) -> u32 {
    size.ilog2()
}

pub(super) fn roughness_for_mip(mip: u32, last: u32) -> f32 {
    if last == 0 {
        0.0
    } else {
        mip as f32 / last as f32
    }
}

pub(super) struct LightCube {
    texture: wgpu::Texture,
    pub(super) view: wgpu::TextureView,
}

impl LightCube {
    pub(super) fn new(
        device: &wgpu::Device,
        size: u32,
        mip_count: u32,
        format: wgpu::TextureFormat,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_sky_cube"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 6,
            },
            mip_level_count: mip_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        });
        Self { texture, view }
    }

    pub(super) fn face_view(&self, face: u32, mip: u32) -> wgpu::TextureView {
        self.texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2),
            base_mip_level: mip,
            mip_level_count: Some(1),
            base_array_layer: face,
            array_layer_count: Some(1),
            ..Default::default()
        })
    }
}

pub(super) struct FaceTarget {
    pub(super) view: wgpu::TextureView,
    pub(super) group: wgpu::BindGroup,
}
