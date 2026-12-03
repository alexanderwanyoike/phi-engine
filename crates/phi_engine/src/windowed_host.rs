use std::sync::Arc;

use phi_core::{App, Vec2};
use phi_input::{InputState, MouseButton as PhiMouseButton};
use crate::host_renderer::HostRenderer;
#[cfg(feature = "live_tools")]
use phi_rpc::RpcTcpServer;
use phi_ui::UiViewport;
use web_time::Instant;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowAttributes, WindowId};

use crate::focus_pause::FocusPause;
use crate::host_error::HostError;
use crate::host_event::HostEvent;
use crate::host_listener::HostListener;
use crate::key_input::key_input;
use crate::quit_requested::quit_requested;
use crate::renderer_start::start_renderer;
use crate::window::WindowConfig;

/// Runs a game in a window. The start function of each target makes the window attributes.
pub(crate) struct WindowedHost<L: HostListener> {
    app: App,
    attributes: WindowAttributes,
    proxy: EventLoopProxy<HostEvent>,
    listener: L,
    window: Option<Arc<Window>>,
    renderer: Option<HostRenderer>,
    last_frame: Instant,
    window_size: (f32, f32),
    focus: FocusPause,
    #[cfg(feature = "live_tools")]
    rpc_server: Option<RpcTcpServer>,
    /// False when only the test hooks step the game.
    #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
    takes_own_steps: bool,
    /// SPIKE: records each frame for `phi run --bench --window`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) bench: Option<crate::bench::BenchRecorder>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<L: HostListener> WindowedHost<L> {
    /// SPIKE: records each frame, with no focus pause, for `phi run --bench --window`.
    pub(crate) fn start_bench(&mut self, recorder: crate::bench::BenchRecorder) {
        self.bench = Some(recorder);
        self.focus = FocusPause::remote_controlled();
    }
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
            focus: FocusPause::default(),
            #[cfg(feature = "live_tools")]
            rpc_server: None,
            #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
            takes_own_steps: true,
            #[cfg(not(target_arch = "wasm32"))]
            bench: None,
        }
    }

    /// Lets the RPC server answer its requests before each frame, with no focus pause.
    #[cfg(feature = "live_tools")]
    pub(crate) fn control_remotely(&mut self, rpc_server: RpcTcpServer) {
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
        let size = window.inner_size();
        self.window_size = (size.width as f32, size.height as f32);
        start_renderer(Arc::clone(&window), self.proxy.clone());
        self.window = Some(window);
        self.update_viewport();
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HostEvent) {
        match event {
            HostEvent::RendererReady(Ok(mut renderer)) => {
                // The window can change size while the GPU device starts.
                renderer.resize(self.window_size.0 as u32, self.window_size.1 as u32);
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(bench) = self.bench.as_mut() {
                    bench.renderer_init_ms = bench.now_s() * 1000.0;
                    bench.note("mode", serde_json::json!("window"));
                    bench.note(
                        "present_mode",
                        serde_json::json!(format!("{:?}", renderer.spike_present_mode())),
                    );
                    bench.note(
                        "size",
                        serde_json::json!([self.window_size.0, self.window_size.1]),
                    );
                }
                #[cfg(all(target_arch = "wasm32", not(feature = "basic")))]
                let _ = js_sys::Reflect::set(
                    &js_sys::global(),
                    &"__phiSpikeAdapter".into(),
                    &renderer.spike_adapter.clone().into(),
                );
                self.renderer = Some(*renderer);
                self.last_frame = Instant::now();
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
                self.listener.started();
            }
            HostEvent::RendererReady(Err(err)) => {
                self.listener.failed(HostError::Graphics(err));
                event_loop.exit();
            }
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
            WindowEvent::Resized(new_size) => {
                self.window_size = (new_size.width as f32, new_size.height as f32);
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(new_size.width, new_size.height);
                }
                self.update_viewport();
            }
            WindowEvent::ScaleFactorChanged { .. } => self.update_viewport(),
            WindowEvent::Focused(focused) => self.focus.set_focused(&mut self.app.world, focused),
            WindowEvent::Occluded(occluded) => {
                self.focus.set_visible(&mut self.app.world, !occluded);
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
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::RedrawRequested if self.renderer.is_some() && self.bench.is_some() => {
                self.bench_frame(event_loop);
            }
            WindowEvent::RedrawRequested if self.renderer.is_some() => {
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
                    // SPIKE: gives the page the GPU pass times, if the backend has timestamps.
                    #[cfg(target_arch = "wasm32")]
                    if let Some(times) = renderer.spike_pass_times() {
                        let list = js_sys::Array::new();
                        for (label, ms) in times.passes {
                            list.push(&label.into());
                            list.push(&ms.into());
                        }
                        let _ = js_sys::Reflect::set(
                            &js_sys::global(),
                            &"__phiPassTimes".into(),
                            &list,
                        );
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

#[cfg(not(target_arch = "wasm32"))]
impl<L: HostListener> WindowedHost<L> {
    /// SPIKE: one frame of `phi run --bench --window`, with the times of each part.
    fn bench_frame(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(bench), Some(renderer)) = (self.bench.as_mut(), self.renderer.as_mut()) else {
            return;
        };
        let start = std::time::Instant::now();
        let dt = (start - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = start;
        bench.play_input(&mut self.app);
        self.app.tick(dt);
        let ticked = std::time::Instant::now();
        if let Err(err) = renderer.render(&mut self.app.world) {
            tracing::warn!(%err, "Frame render error");
        }
        let rendered = std::time::Instant::now();
        // The wait for the surface texture is the display, not frame work.
        bench.frame(
            start,
            (ticked - start).as_secs_f64() * 1000.0,
            (rendered - ticked).as_secs_f64() * 1000.0 - renderer.spike_acquire_ms,
        );
        while let Some(times) = renderer.spike_pass_times() {
            bench.pass_times(times);
        }
        if bench.done() {
            phi_render::spike::save_pipeline_cache();
            crate::bench::write_result(&bench.summary());
            event_loop.exit();
            return;
        }
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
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

    /// Gives the interface the size of the window in physical pixels and the display scale.
    fn update_viewport(&mut self) {
        if let Some(window) = self.window.as_ref() {
            let size = window.inner_size();
            self.app.world.resource_or_default::<UiViewport>().resize(
                size.width,
                size.height,
                window.scale_factor() as f32,
            );
        }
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
