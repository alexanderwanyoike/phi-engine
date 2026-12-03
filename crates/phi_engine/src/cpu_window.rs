//! SPIKE (renderer choice spike, never merged): the Basic level window renderer. It draws with
//! `phi_render::spike_cpu::CpuRenderer`, and shows the pixels with softbuffer on the desktop
//! and with `putImageData` in a 2D canvas on the web.
//!
//! The render scale comes from `PHI_SPIKE_CPU_SCALE` on the desktop and from
//! `globalThis.PHI_SPIKE_CPU_SCALE` on the web (default 1). At 0.5 the desktop doubles each
//! pixel, and the web gives a canvas of half the size, which the browser scales up.

use std::sync::Arc;

use phi_core::World;
use phi_render::spike::PassTimes;
use phi_render::spike_cpu::CpuRenderer;
use phi_render::RenderError;
use winit::window::Window;

pub struct CpuWindowRenderer {
    cpu: CpuRenderer,
    scale: f32,
    #[cfg(not(target_arch = "wasm32"))]
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    #[cfg(target_arch = "wasm32")]
    canvas: web_sys::HtmlCanvasElement,
    #[cfg(target_arch = "wasm32")]
    context: web_sys::CanvasRenderingContext2d,
    #[cfg(target_arch = "wasm32")]
    rgba: Vec<u8>,
    size: (u32, u32),
    last: Option<PassTimes>,
    pub spike_acquire_ms: f64,
}

fn scale() -> f32 {
    #[cfg(not(target_arch = "wasm32"))]
    let value = std::env::var("PHI_SPIKE_CPU_SCALE").ok();
    #[cfg(target_arch = "wasm32")]
    let value = js_sys::Reflect::get(&js_sys::global(), &"PHI_SPIKE_CPU_SCALE".into())
        .ok()
        .and_then(|v| v.as_f64())
        .map(|v| v.to_string());
    value
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| *v > 0.0 && *v <= 1.0)
        .unwrap_or(1.0)
}

impl CpuWindowRenderer {
    pub async fn new(window: Arc<Window>) -> Result<Self, RenderError> {
        let size = window.inner_size();
        let (width, height) = (size.width.max(1), size.height.max(1));
        let scale = scale();
        tracing::info!(target: "phi_spike", scale, "spike: Basic level CPU renderer");
        #[cfg(not(target_arch = "wasm32"))]
        let surface = {
            let context = softbuffer::Context::new(Arc::clone(&window))
                .map_err(|e| RenderError::CpuPresent(e.to_string()))?;
            softbuffer::Surface::new(&context, Arc::clone(&window))
                .map_err(|e| RenderError::CpuPresent(e.to_string()))?
        };
        #[cfg(target_arch = "wasm32")]
        let (canvas, context) = {
            use wasm_bindgen::JsCast;
            use winit::platform::web::WindowExtWebSys;
            let canvas = window
                .canvas()
                .ok_or_else(|| RenderError::CpuPresent("no canvas".to_owned()))?;
            let context = canvas
                .get_context("2d")
                .ok()
                .flatten()
                .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())
                .ok_or_else(|| RenderError::CpuPresent("no 2D context".to_owned()))?;
            (canvas, context)
        };
        let mut renderer = Self {
            cpu: CpuRenderer::new(1, 1),
            scale,
            #[cfg(not(target_arch = "wasm32"))]
            surface,
            #[cfg(target_arch = "wasm32")]
            canvas,
            #[cfg(target_arch = "wasm32")]
            context,
            #[cfg(target_arch = "wasm32")]
            rgba: Vec::new(),
            size: (0, 0),
            last: None,
            spike_acquire_ms: 0.0,
        };
        renderer.resize(width, height);
        Ok(renderer)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.size = (width, height);
        let (sw, sh) = (
            ((width as f32 * self.scale) as u32).max(1),
            ((height as f32 * self.scale) as u32).max(1),
        );
        self.cpu.resize(sw, sh);
        #[cfg(not(target_arch = "wasm32"))]
        {
            use std::num::NonZeroU32;
            let _ = self.surface.resize(
                NonZeroU32::new(width).unwrap_or(NonZeroU32::MIN),
                NonZeroU32::new(height).unwrap_or(NonZeroU32::MIN),
            );
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.canvas.set_width(sw);
            self.canvas.set_height(sh);
        }
    }

    pub fn render(&mut self, world: &mut World) -> Result<(), RenderError> {
        self.cpu.render(world);
        let start = web_time::Instant::now();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (w, h) = (self.size.0 as usize, self.size.1 as usize);
            let (sw, sh) = self.cpu.size();
            let (sw, sh) = (sw as usize, sh as usize);
            let mut buffer = self
                .surface
                .buffer_mut()
                .map_err(|e| RenderError::CpuPresent(e.to_string()))?;
            if (sw, sh) == (w, h) {
                buffer.copy_from_slice(&self.cpu.pixels);
            } else {
                for y in 0..h {
                    let sy = (y * sh / h).min(sh - 1);
                    for x in 0..w {
                        buffer[y * w + x] = self.cpu.pixels[sy * sw + (x * sw / w).min(sw - 1)];
                    }
                }
            }
            buffer
                .present()
                .map_err(|e| RenderError::CpuPresent(e.to_string()))?;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let (sw, sh) = self.cpu.size();
            self.cpu.rgba(&mut self.rgba);
            let data = web_sys::ImageData::new_with_u8_clamped_array_and_sh(
                wasm_bindgen::Clamped(&self.rgba),
                sw,
                sh,
            )
            .map_err(|_| RenderError::CpuPresent("ImageData".to_owned()))?;
            self.context
                .put_image_data(&data, 0.0, 0.0)
                .map_err(|_| RenderError::CpuPresent("putImageData".to_owned()))?;
        }
        self.cpu.times.present_ms = start.elapsed().as_secs_f64() * 1000.0;
        self.last = Some(PassTimes::from_cpu(&self.cpu.times));
        #[cfg(target_arch = "wasm32")]
        publish_times(&self.cpu.times);
        Ok(())
    }

    pub fn spike_pass_times(&mut self) -> Option<PassTimes> {
        self.last.take()
    }

    pub fn spike_present_mode(&self) -> &'static str {
        "softbuffer"
    }
}

/// Gives the page the part times of the last frame, as `globalThis.__phiCpuTimes`.
#[cfg(target_arch = "wasm32")]
fn publish_times(times: &phi_render::spike_cpu::CpuFrameTimes) {
    let array = js_sys::Array::new();
    for value in [
        times.geometry_ms,
        times.raster_ms,
        times.post_ms,
        times.ui_ms,
        times.present_ms,
    ] {
        array.push(&value.into());
    }
    let _ = js_sys::Reflect::set(&js_sys::global(), &"__phiCpuTimes".into(), &array);
}
