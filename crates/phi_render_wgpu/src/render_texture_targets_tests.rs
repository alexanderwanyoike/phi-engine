use phi_render::{RenderLevel, RenderTextureDesc};
use phi_scene::{RenderTextureSize, RenderTextures};

use crate::render_texture_targets::RenderTextureTargets;
use crate::RenderError;

const LIMIT: u32 = 64;

/// The queue must live as long as the device, or the device makes no command encoder.
fn device() -> (wgpu::Device, wgpu::Queue) {
    let adapter = crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).unwrap();
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits {
            max_texture_dimension_2d: LIMIT,
            ..wgpu::Limits::downlevel_defaults()
        },
        ..Default::default()
    }))
    .unwrap()
}

fn feed(size: RenderTextureSize) -> Vec<RenderTextureDesc> {
    let textures = RenderTextures::new([("feed".to_owned(), size)].into()).unwrap();
    let (id, size) = textures.get("feed").unwrap();
    vec![RenderTextureDesc {
        id,
        name: "feed".to_owned(),
        size,
    }]
}

fn prepare(
    targets: &mut RenderTextureTargets,
    device: &wgpu::Device,
    textures: &[RenderTextureDesc],
    output: (u32, u32),
) -> Result<(u32, u32), RenderError> {
    let mut encoder = device.create_command_encoder(&Default::default());
    targets.prepare(
        device,
        &mut encoder,
        textures,
        output,
        RenderLevel::Standard,
    )?;
    Ok(targets.get(textures[0].id)?.size())
}

#[test]
fn a_scaled_texture_above_the_limit_draws_smaller_and_warns_once_until_it_fits_again() {
    let (device, _queue) = device();
    let mut targets = RenderTextureTargets::new(&device);
    let textures = feed(RenderTextureSize::Scale(1.0));

    let log = phi_test_log::log_text(|| {
        for _ in 0..3 {
            let size = prepare(&mut targets, &device, &textures, (100, 50)).unwrap();
            assert_eq!(size, (64, 32));
        }
        let size = prepare(&mut targets, &device, &textures, (60, 30)).unwrap();
        assert_eq!(size, (60, 30));
        prepare(&mut targets, &device, &textures, (100, 50)).unwrap();
    });

    let warnings: Vec<_> = log.lines().filter(|line| line.contains("WARN")).collect();
    assert_eq!(warnings.len(), 2, "{log}");
    for warning in warnings {
        for text in ["\"feed\"", "100 by 50", "at most 64 pixels", "64 by 32"] {
            assert!(warning.contains(text), "{text} is not in {log}");
        }
    }
}

#[test]
fn a_fixed_texture_above_the_limit_is_an_error() {
    let (device, _queue) = device();
    let mut targets = RenderTextureTargets::new(&device);
    let textures = feed(RenderTextureSize::Pixels(100, 10));

    let error = prepare(&mut targets, &device, &textures, (10, 10)).unwrap_err();

    assert!(
        matches!(
            error,
            RenderError::RenderTextureSize {
                width: 100,
                height: 10,
                max: LIMIT,
                ..
            }
        ),
        "{error}"
    );
}
