use std::sync::Arc;

use phi_core::{App, Vec2};
use phi_input::{InputState, KeyCode, MouseButton as PhiMouseButton};
use phi_render::WindowedRenderer;
#[cfg(feature = "live_tools")]
use phi_rpc::RpcTcpServer;
use phi_scene::{HudOverlay, PostProcessSettings};
use web_time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode as WinitKey, PhysicalKey};
use winit::window::{Window, WindowId};

pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

fn map_winit_key(code: WinitKey) -> Option<KeyCode> {
    match code {
        WinitKey::KeyA => Some(KeyCode::A),
        WinitKey::KeyB => Some(KeyCode::B),
        WinitKey::KeyC => Some(KeyCode::C),
        WinitKey::KeyD => Some(KeyCode::D),
        WinitKey::KeyE => Some(KeyCode::E),
        WinitKey::KeyF => Some(KeyCode::F),
        WinitKey::KeyG => Some(KeyCode::G),
        WinitKey::KeyH => Some(KeyCode::H),
        WinitKey::KeyI => Some(KeyCode::I),
        WinitKey::KeyJ => Some(KeyCode::J),
        WinitKey::KeyK => Some(KeyCode::K),
        WinitKey::KeyL => Some(KeyCode::L),
        WinitKey::KeyM => Some(KeyCode::M),
        WinitKey::KeyN => Some(KeyCode::N),
        WinitKey::KeyO => Some(KeyCode::O),
        WinitKey::KeyP => Some(KeyCode::P),
        WinitKey::KeyQ => Some(KeyCode::Q),
        WinitKey::KeyR => Some(KeyCode::R),
        WinitKey::KeyS => Some(KeyCode::S),
        WinitKey::KeyT => Some(KeyCode::T),
        WinitKey::KeyU => Some(KeyCode::U),
        WinitKey::KeyV => Some(KeyCode::V),
        WinitKey::KeyW => Some(KeyCode::W),
        WinitKey::KeyX => Some(KeyCode::X),
        WinitKey::KeyY => Some(KeyCode::Y),
        WinitKey::KeyZ => Some(KeyCode::Z),
        WinitKey::Digit0 => Some(KeyCode::Digit0),
        WinitKey::Digit1 => Some(KeyCode::Digit1),
        WinitKey::Digit2 => Some(KeyCode::Digit2),
        WinitKey::Digit3 => Some(KeyCode::Digit3),
        WinitKey::Digit4 => Some(KeyCode::Digit4),
        WinitKey::Digit5 => Some(KeyCode::Digit5),
        WinitKey::Digit6 => Some(KeyCode::Digit6),
        WinitKey::Digit7 => Some(KeyCode::Digit7),
        WinitKey::Digit8 => Some(KeyCode::Digit8),
        WinitKey::Digit9 => Some(KeyCode::Digit9),
        WinitKey::ArrowUp => Some(KeyCode::Up),
        WinitKey::ArrowDown => Some(KeyCode::Down),
        WinitKey::ArrowLeft => Some(KeyCode::Left),
        WinitKey::ArrowRight => Some(KeyCode::Right),
        WinitKey::Space => Some(KeyCode::Space),
        WinitKey::ShiftLeft | WinitKey::ShiftRight => Some(KeyCode::Shift),
        WinitKey::ControlLeft | WinitKey::ControlRight => Some(KeyCode::Control),
        WinitKey::AltLeft | WinitKey::AltRight => Some(KeyCode::Alt),
        WinitKey::Tab => Some(KeyCode::Tab),
        WinitKey::Enter => Some(KeyCode::Enter),
        WinitKey::Escape => Some(KeyCode::Escape),
        WinitKey::Backspace => Some(KeyCode::Backspace),
        WinitKey::Equal => Some(KeyCode::Plus),
        WinitKey::Minus => Some(KeyCode::Minus),
        _ => None,
    }
}

struct WindowedHost {
    app: App,
    config: WindowConfig,
    window: Option<Arc<Window>>,
    renderer: Option<WindowedRenderer>,
    last_frame: Instant,
    window_size: (f32, f32),
    #[cfg(feature = "live_tools")]
    rpc_server: Option<RpcTcpServer>,
}

impl WindowedHost {
    fn new(app: App, config: WindowConfig) -> Self {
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
                    if let Err(err) = renderer.render(&mut self.app.world) {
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

pub fn run_windowed(app: App, config: WindowConfig) {
    run_host(WindowedHost::new(app, config));
}

/// Opens the window, and answers the requests of the server before each frame.
#[cfg(feature = "live_tools")]
pub(crate) fn run_windowed_with_rpc(app: App, config: WindowConfig, rpc_server: RpcTcpServer) {
    let mut host = WindowedHost::new(app, config);
    host.rpc_server = Some(rpc_server);
    run_host(host);
}

fn run_host(mut host: WindowedHost) {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut host).expect("event loop failed");
}
