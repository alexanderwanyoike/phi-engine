//! Tests headless renderers that start and stop on several threads at once.

use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

use phi_core::World;
use phi_render::FrameDesc;
use phi_render_wgpu::HeadlessRenderer;

#[test]
fn headless_renderers_can_start_and_stop_on_many_threads_at_once() {
    let threads: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                for _ in 0..5 {
                    drop(HeadlessRenderer::new(64, 64).expect("headless renderer"));
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().expect("a renderer thread panicked");
    }
}

#[test]
fn headless_renderers_capture_frames_on_several_threads() {
    let renderers: Vec<_> = (0..4)
        .map(|_| HeadlessRenderer::new(320, 180).expect("headless renderer"))
        .collect();
    let start = Arc::new(Barrier::new(renderers.len()));
    let threads: Vec<_> = renderers
        .into_iter()
        .map(|mut renderer| {
            let start = Arc::clone(&start);
            std::thread::spawn(move || {
                let frame = FrameDesc::extract(&World::new());
                (0..8)
                    .map(|_| {
                        start.wait();
                        renderer
                            .render_to_rgba8(&frame, None)
                            .map(|bytes| bytes.len())
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    for thread in threads {
        for result in thread.join().expect("a renderer thread panicked") {
            assert_eq!(result.expect("the capture completed"), 320 * 180 * 4);
        }
    }
}

/// The adapter of the software driver, from a new instance that sends the names to the driver.
///
/// The Vulkan loader is the same for each driver. The NVIDIA driver can wait for ever in the test.
/// Only the devices are from the software driver. Each new instance still loads all drivers.
fn software_adapter() -> Option<wgpu::Adapter> {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::VULKAN;
    descriptor.flags |= wgpu::InstanceFlags::DEBUG;
    let software = wgpu::RequestAdapterOptions {
        force_fallback_adapter: true,
        ..Default::default()
    };
    pollster::block_on(wgpu::Instance::new(descriptor).request_adapter(&software)).ok()
}

/// Vulkan loaders before 1.4.345 can crash here without the lock in the Phi fork of `wgpu-hal`
/// (`docs/RENDERING.md`, Vulkan Loader Lock). The crash is a race, so a pass is not a proof.
#[test]
fn instances_and_devices_can_start_and_stop_while_other_threads_name_objects() {
    let Some(adapter) = software_adapter() else {
        eprintln!("skipped: this computer has no Vulkan software driver");
        return;
    };
    let device = || {
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("a GPU device")
    };
    let end = Instant::now() + Duration::from_secs(3);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while Instant::now() < end {
                software_adapter().expect("a GPU adapter");
            }
        });
        for _ in 0..4 {
            scope.spawn(|| {
                while Instant::now() < end {
                    drop(device());
                }
            });
            scope.spawn(|| {
                let (device, _queue) = device();
                while Instant::now() < end {
                    drop(device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("named"),
                        size: 64,
                        usage: wgpu::BufferUsages::UNIFORM,
                        mapped_at_creation: false,
                    }));
                }
            });
        }
    });
}
