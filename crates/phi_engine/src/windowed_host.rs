use std::sync::Arc;

use phi_core::{App, Vec2};
use phi_input::{InputState, MouseButton as PhiMouseButton};
#[cfg(not(target_arch = "wasm32"))]
use phi_render::DisplaySettings;
use phi_render::{WindowMode, WindowedRenderer};
#[cfg(feature = "live_tools")]
use phi_rpc::RpcTcpServer;
use phi_ui::UiViewport;
use web_time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowAttributes, WindowId};

use crate::focus_pause::FocusPause;
#[cfg(not(target_arch = "wasm32"))]
use crate::frame_pacer::FramePacer;
use crate::frame_requests::FrameRequests;
#[cfg(not(target_arch = "wasm32"))]
use crate::fullscreen::fullscreen;
use crate::host_error::HostError;
use crate::host_event::HostEvent;
use crate::host_listener::HostListener;
use crate::key_input::key_input;
use crate::quit_requested::quit_requested;
use crate::renderer_start::start_renderer;
use crate::scaled_size::size_for_scale;
use crate::window::WindowConfig;

/// Runs a game in a window. The start function of each target makes the window attributes.
pub(crate) struct WindowedHost<L: HostListener> {
    app: App,
    attributes: WindowAttributes,
    proxy: EventLoopProxy<HostEvent>,
    listener: L,
    window: Option<Arc<Window>>,
    renderer: Option<WindowedRenderer>,
    last_frame: Instant,
    window_size: (f32, f32),
    /// The display scale of the window, such as 2 on a high-density screen.
    scale_factor: f64,
    focus: FocusPause,
    frames: FrameRequests,
    /// The display settings that the host applied last.
    #[cfg(not(target_arch = "wasm32"))]
    display: DisplaySettings,
    #[cfg(not(target_arch = "wasm32"))]
    pacer: FramePacer,
    #[cfg(feature = "live_tools")]
    rpc_server: Option<RpcTcpServer>,
    /// False when only the test hooks step the game.
    #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
    takes_own_steps: bool,
}

impl<L: HostListener> WindowedHost<L> {
    pub(crate) fn new(
        app: App,
        config: &WindowConfig,
        attributes: WindowAttributes,
        proxy: EventLoopProxy<HostEvent>,
        listener: L,
    ) -> Self {
        let size = (config.width as f32, config.height as f32);
        Self {
            app,
            attributes,
            proxy,
            listener,
            window: None,
            renderer: None,
            last_frame: Instant::now(),
            window_size: size,
            scale_factor: 1.0,
            focus: FocusPause::default(),
            frames: FrameRequests::default(),
            #[cfg(not(target_arch = "wasm32"))]
            display: DisplaySettings::default(),
            #[cfg(not(target_arch = "wasm32"))]
            pacer: FramePacer::new(None),
            #[cfg(feature = "live_tools")]
            rpc_server: None,
            #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
            takes_own_steps: true,
        }
    }

    /// Lets the RPC server answer its requests when they come and before each frame, with no
    /// focus pause.
    #[cfg(feature = "live_tools")]
    pub(crate) fn control_remotely(&mut self, mut rpc_server: RpcTcpServer) {
        let proxy = self.proxy.clone();
        rpc_server.wake_on_request(move || {
            if proxy.send_event(HostEvent::RpcRequest).is_err() {
                tracing::debug!("The game stopped before it answered an RPC request");
            }
        });
        self.rpc_server = Some(rpc_server);
        self.focus = FocusPause::remote_controlled();
    }
}

impl<L: HostListener> ApplicationHandler<HostEvent> for WindowedHost<L> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let window = Arc::new(
            event_loop
                .create_window(self.attributes.clone())
                .expect("failed to create OS window"),
        );
        self.scale_factor = window.scale_factor();
        let size = window.inner_size();
        start_renderer(Arc::clone(&window), self.proxy.clone());
        self.window = Some(window);
        self.resize(size);
        #[cfg(not(target_arch = "wasm32"))]
        self.apply_display_settings();
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HostEvent) {
        match event {
            HostEvent::RendererReady(Ok(mut renderer)) => {
                // The window can change size while the GPU device starts.
                renderer.resize(self.window_size.0 as u32, self.window_size.1 as u32);
                self.renderer = Some(*renderer);
                self.last_frame = Instant::now();
                if let Some(window) = self.window.as_ref() {
                    self.frames.next_frame(window.as_ref());
                }
                self.listener.started();
                #[cfg(feature = "live_tools")]
                self.answer_rpc_requests(event_loop);
            }
            HostEvent::RendererReady(Err(err)) => {
                self.listener.failed(HostError::Graphics(err));
                event_loop.exit();
            }
            // A hidden window draws no frames, so the host answers each request when it comes.
            #[cfg(feature = "live_tools")]
            HostEvent::RpcRequest => self.answer_rpc_requests(event_loop),
            #[cfg(target_arch = "wasm32")]
            HostEvent::Stop => event_loop.exit(),
            #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
            HostEvent::RunTestHook(hook) => {
                let renderer = self
                    .renderer
                    .as_mut()
                    .expect("a page gets the game handle when the renderer is ready");
                hook(&mut self.app, renderer);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => self.resize(new_size),
            WindowEvent::ScaleFactorChanged {
                scale_factor,
                mut inner_size_writer,
            } => {
                let old_size =
                    PhysicalSize::new(self.window_size.0 as u32, self.window_size.1 as u32);
                let size = size_for_scale(
                    old_size,
                    self.scale_factor,
                    scale_factor,
                    self.window_mode(),
                );
                self.scale_factor = scale_factor;
                if let Err(err) = inner_size_writer.request_inner_size(size) {
                    tracing::debug!(%err, "winit did not take the window size for the new scale");
                }
                // The next frame draws at the new size, before winit gives the Resized event.
                self.resize(size);
            }
            WindowEvent::Focused(focused) => self.focus.set_focused(&mut self.app.world, focused),
            WindowEvent::Occluded(occluded) => {
                self.focus.set_visible(&mut self.app.world, !occluded);
                if let Some(window) = self.window.as_ref() {
                    self.frames.set_visible(!occluded, window.as_ref());
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    let pressed = event.state == ElementState::Pressed;
                    key_input(&mut self.app.world, code, pressed);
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
                    input.set_mouse_ndc(Vec2::new(nx, ny));
                }
            }
            // The game starts when its renderer is ready.
            WindowEvent::RedrawRequested if self.renderer.is_some() => {
                #[cfg(not(target_arch = "wasm32"))]
                self.pace_frame();
                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
                self.last_frame = now;

                #[cfg(feature = "live_tools")]
                if let Some(rpc) = self.rpc_server.as_mut() {
                    rpc.poll(&mut self.app);
                }
                if self.takes_own_steps() {
                    self.app.tick(dt);
                    #[cfg(target_arch = "wasm32")]
                    if let Some(error) = self.script_error() {
                        // A page has no script reload and no console for the player, so a
                        // script error stops the game.
                        self.listener.failed(HostError::Script(error));
                        event_loop.exit();
                        return;
                    }
                }

                if quit_requested(&self.app.world) {
                    event_loop.exit();
                    return;
                }

                if let Some(renderer) = self.renderer.as_mut() {
                    if let Err(err) = renderer.render(&mut self.app.world) {
                        tracing::warn!(%err, "Frame render error");
                    }
                }
                if let Some(window) = self.window.as_ref() {
                    self.frames.next_frame(window.as_ref());
                }
            }
            _ => {}
        }
    }
}

impl<L: HostListener> WindowedHost<L> {
    #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
    fn takes_own_steps(&self) -> bool {
        self.takes_own_steps
    }

    #[cfg(not(all(target_arch = "wasm32", feature = "test_hooks")))]
    fn takes_own_steps(&self) -> bool {
        true
    }

    /// Gives the renderer the size of the window in physical pixels, so that the picture is
    /// sharp at each display scale. Gives the interface the size and the display scale.
    fn resize(&mut self, size: PhysicalSize<u32>) {
        if let Some(window) = self.window.as_ref() {
            self.frames
                .set_size(size.width, size.height, window.as_ref());
        }
        self.window_size = (size.width as f32, size.height as f32);
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.resize(size.width, size.height);
        }
        self.app.world.resource_or_default::<UiViewport>().resize(
            size.width,
            size.height,
            self.scale_factor as f32,
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn window_mode(&self) -> WindowMode {
        self.display.window_mode
    }

    /// A page ignores the window mode.
    #[cfg(target_arch = "wasm32")]
    fn window_mode(&self) -> WindowMode {
        WindowMode::Windowed
    }
}

#[cfg(feature = "live_tools")]
impl<L: HostListener> WindowedHost<L> {
    /// Answers the waiting RPC requests. The game starts when its renderer is ready, so the
    /// requests wait until then. A request can quit the game, and a hidden window draws no
    /// frame that would see the quit.
    fn answer_rpc_requests(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_none() {
            return;
        }
        if let Some(rpc) = self.rpc_server.as_mut() {
            rpc.poll(&mut self.app);
        }
        if quit_requested(&self.app.world) {
            event_loop.exit();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<L: HostListener> WindowedHost<L> {
    fn pace_frame(&mut self) {
        self.apply_display_settings();
        self.pacer.wait();
    }

    /// Applies each display setting that changed. The renderer is not ready when the window
    /// opens, so it gets the vsync setting at each frame, and it changes only for a new value.
    fn apply_display_settings(&mut self) {
        let settings = self
            .app
            .world
            .get_resource::<DisplaySettings>()
            .copied()
            .unwrap_or_default();
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.set_vsync(settings.vsync);
        }
        if settings.frame_limit != self.display.frame_limit {
            self.pacer.set_limit(settings.frame_limit.per_second());
        }
        if settings.window_mode != self.display.window_mode {
            if let Some(window) = self.window.as_ref() {
                window.set_fullscreen(fullscreen(window, settings.window_mode));
            }
        }
        self.display = settings;
    }
}

#[cfg(target_arch = "wasm32")]
impl<L: HostListener> WindowedHost<L> {
    fn script_error(&self) -> Option<String> {
        self.app
            .world
            .get_resource::<phi_script::ScriptRuntime>()
            .and_then(|scripts| scripts.first_error().map(str::to_owned))
    }
}

#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
impl<L: HostListener> WindowedHost<L> {
    /// Lets only the test hooks step the game, with no focus pause. The host still draws each
    /// frame.
    pub(crate) fn step_only_by_test_hooks(&mut self) {
        self.takes_own_steps = false;
        self.focus = FocusPause::remote_controlled();
    }
}
