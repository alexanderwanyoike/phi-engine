use std::sync::Arc;

use phi_core::{App, Vec2};
use phi_input::{InputState, MouseButton as PhiMouseButton};
use phi_render::WindowedRenderer;
#[cfg(feature = "live_tools")]
use phi_rpc::RpcTcpServer;
use phi_scene::{HudOverlay, PostProcessSettings};
use web_time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode as WinitKey, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::key_map::map_winit_key;
use crate::window::WindowConfig;

pub(crate) struct WindowedHost {
    app: App,
    config: WindowConfig,
    window: Option<Arc<Window>>,
    renderer: Option<WindowedRenderer>,
    last_frame: Instant,
    window_size: (f32, f32),
    #[cfg(feature = "live_tools")]
    pub(crate) rpc_server: Option<RpcTcpServer>,
}

impl WindowedHost {
    pub(crate) fn new(app: App, config: WindowConfig) -> Self {
        let size = (config.width as f32, config.height as f32);
        Self {
            app,
            config,
            window: None,
            renderer: None,
            last_frame: Instant::now(),
            window_size: size,
            #[cfg(feature = "live_tools")]
            rpc_server: None,
        }
    }
}

impl ApplicationHandler for WindowedHost {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(&self.config.title)
            .with_inner_size(LogicalSize::new(self.config.width, self.config.height));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("failed to create OS window"),
        );
        let size = window.inner_size();
        self.window_size = (size.width as f32, size.height as f32);
        let renderer = pollster::block_on(WindowedRenderer::new(Arc::clone(&window)))
            .expect("failed to initialize wgpu renderer");
        self.window = Some(window);
        self.renderer = Some(renderer);
        self.last_frame = Instant::now();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                self.window_size = (new_size.width as f32, new_size.height as f32);
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(new_size.width, new_size.height);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    let pressed = event.state == ElementState::Pressed;
                    if code == WinitKey::Escape && pressed {
                        event_loop.exit();
                        return;
                    }
                    if pressed && (code == WinitKey::Equal || code == WinitKey::Minus) {
                        if let Some(pp) = self.app.world.get_resource_mut::<PostProcessSettings>() {
                            let delta = if code == WinitKey::Equal { 0.1 } else { -0.1 };
                            pp.bloom_intensity = (pp.bloom_intensity + delta).clamp(0.0, 2.0);
                            tracing::info!(bloom = pp.bloom_intensity, "Adjusted bloom intensity");
                        }
                    }
                    if let Some(mapped) = map_winit_key(code) {
                        if let Some(input) = self.app.world.get_resource_mut::<InputState>() {
                            input.set_key(mapped, pressed);
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = state == ElementState::Pressed;
                let mapped = match button {
                    MouseButton::Left => Some(PhiMouseButton::Left),
                    MouseButton::Right => Some(PhiMouseButton::Right),
                    MouseButton::Middle => Some(PhiMouseButton::Middle),
                    _ => None,
                };
                if let (Some(btn), Some(input)) =
                    (mapped, self.app.world.get_resource_mut::<InputState>())
                {
                    input.set_mouse_button(btn, pressed);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(input) = self.app.world.get_resource_mut::<InputState>() {
                    let nx = (position.x as f32 / self.window_size.0.max(1.0)) * 2.0 - 1.0;
                    let ny = 1.0 - (position.y as f32 / self.window_size.1.max(1.0)) * 2.0;
                    input.mouse_ndc = Vec2::new(nx, ny);
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
                self.last_frame = now;

                #[cfg(feature = "live_tools")]
                if let Some(rpc) = self.rpc_server.as_mut() {
                    rpc.poll(&mut self.app);
                }
                self.app.tick(dt);

                if let (Some(win), Some(hud)) = (
                    self.window.as_ref(),
                    self.app.world.get_resource::<HudOverlay>(),
                ) {
                    if !hud.status_title.is_empty() {
                        win.set_title(&format!("{} — {}", self.config.title, hud.status_title));
                    }
                }

                if let Some(renderer) = self.renderer.as_mut() {
                    if let Err(err) = renderer.render(&self.app.world) {
                        tracing::warn!(%err, "Frame render error");
                    }
                }
                if let Some(win) = self.window.as_ref() {
                    win.request_redraw();
                }
            }
            _ => {}
        }
    }
}
