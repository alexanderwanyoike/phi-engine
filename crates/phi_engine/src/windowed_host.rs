#[cfg(not(target_arch = "wasm32"))]
use std::num::NonZeroU32;
use std::sync::Arc;

use phi_core::App;
use phi_input::{Cursor, CursorState};
use phi_input::{InputState, MouseButton as PhiMouseButton};
#[cfg(target_arch = "wasm32")]
use phi_render::FramePresentation;
#[cfg(feature = "live_tools")]
use phi_render::RenderPreference;
#[cfg(not(target_arch = "wasm32"))]
use phi_render::WindowSize;
use phi_render::{with_frame, DisplayControl, FrameLimit, FrameRenderer, RenderInfo};
#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use phi_render::{RenderLevel, RenderSettings};
#[cfg(not(target_arch = "wasm32"))]
use phi_render_cpu::CpuWindowRenderer;
#[cfg(all(target_arch = "wasm32", feature = "basic"))]
use phi_render_cpu::{CpuCanvasRenderer, CpuRenderError};
#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use phi_render_wgpu::RenderError;
#[cfg(all(target_arch = "wasm32", feature = "webgpu"))]
use phi_render_wgpu::SurfaceFrameError;
#[cfg(feature = "live_tools")]
use phi_rpc::RpcTcpServer;
#[cfg(not(target_arch = "wasm32"))]
use phi_storage::Storage;
use phi_ui::UiViewport;
use web_time::Instant;
use winit::application::ApplicationHandler;
#[cfg(not(target_arch = "wasm32"))]
use winit::dpi::LogicalSize;
use winit::dpi::PhysicalSize;
#[cfg(not(target_arch = "wasm32"))]
use winit::event::InnerSizeWriter;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, StartCause, WindowEvent};
use winit::event_loop::ActiveEventLoop;
#[cfg(not(target_arch = "wasm32"))]
use winit::event_loop::ControlFlow;
#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use winit::event_loop::EventLoopProxy;
use winit::keyboard::PhysicalKey;
#[cfg(all(target_arch = "wasm32", feature = "basic"))]
use winit::platform::web::WindowExtWebSys;
use winit::window::{Window, WindowAttributes, WindowId};

use crate::active_renderer::ActiveRenderer;
#[cfg(target_arch = "wasm32")]
use crate::browser_audio::resume_audio;
#[cfg(not(target_arch = "wasm32"))]
use crate::cursor_grab::CursorGrab;
use crate::display_clock::DisplayClock;
use crate::focus_pause::FocusPause;
use crate::frame_error_log::FrameErrorLog;
#[cfg(not(target_arch = "wasm32"))]
use crate::frame_pacer::FramePacer;
use crate::frame_requests::FrameRequests;
#[cfg(target_arch = "wasm32")]
use crate::fullscreen_sync::sync_fullscreen;
use crate::host_error::HostError;
use crate::host_event::HostEvent;
use crate::host_listener::HostListener;
use crate::key_input::key_input;
use crate::last_saves::finish_last_saves;
use crate::mouse_motion::mouse_motion;
#[cfg(target_arch = "wasm32")]
use crate::page_display::page_display;
#[cfg(target_arch = "wasm32")]
use crate::pointer_lock_change::BrowserEscape;
use crate::presentation_clock::PresentationClock;
use crate::quit_requested::quit_requested;
#[cfg(not(target_arch = "wasm32"))]
use crate::renderer_start::start_opengl_renderer;
#[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
use crate::renderer_start::start_renderer;
#[cfg(feature = "live_tools")]
use crate::rpc_requests::answer_requests;
#[cfg(target_arch = "wasm32")]
use crate::web_fullscreen::WebFullscreen;
#[cfg(target_arch = "wasm32")]
use crate::web_pointer_lock::WebPointerLock;
use crate::window::WindowConfig;
use crate::window_metrics::WindowMetrics;
#[cfg(not(target_arch = "wasm32"))]
use crate::window_modes::{StartGuard, WindowModes, WinitDisplay};
use crate::window_pointer::WindowPointer;
#[cfg(not(target_arch = "wasm32"))]
use crate::window_start::WindowStart;

/// Runs a game in a window. The start function of each target makes the window attributes.
pub(crate) struct WindowedHost<L: HostListener> {
    app: App,
    attributes: WindowAttributes,
    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    proxy: EventLoopProxy<HostEvent>,
    listener: L,
    window: Option<Arc<Window>>,
    renderer: Option<ActiveRenderer>,
    #[cfg(target_arch = "wasm32")]
    first_frame_submitted: bool,
    #[cfg(target_arch = "wasm32")]
    pointer_lock: Option<WebPointerLock>,
    #[cfg(target_arch = "wasm32")]
    fullscreen: Option<WebFullscreen>,
    #[cfg(target_arch = "wasm32")]
    browser_escape: BrowserEscape,
    last_frame: Instant,
    presentation_clock: PresentationClock,
    frame_errors: FrameErrorLog,
    metrics: WindowMetrics,
    pointer: WindowPointer,
    focus: FocusPause,
    frames: FrameRequests,
    #[cfg(not(target_arch = "wasm32"))]
    pacer: FramePacer,
    #[cfg(not(target_arch = "wasm32"))]
    cursor_grab: CursorGrab,
    #[cfg(not(target_arch = "wasm32"))]
    window_modes: Option<WindowModes<WinitDisplay>>,
    #[cfg(not(target_arch = "wasm32"))]
    default_size: LogicalSize<u32>,
    display_clock: DisplayClock,
    #[cfg(feature = "live_tools")]
    rpc_server: Option<RpcTcpServer>,
    #[cfg(feature = "live_tools")]
    applied_render_level: RenderPreference,
    /// False when only the test hooks step the game.
    #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
    takes_own_steps: bool,
}

impl<L: HostListener> WindowedHost<L> {
    pub(crate) fn new(
        app: App,
        config: &WindowConfig,
        attributes: WindowAttributes,
        #[cfg(not(all(target_arch = "wasm32", feature = "basic")))] proxy: EventLoopProxy<
            HostEvent,
        >,
        listener: L,
    ) -> Self {
        #[cfg(feature = "live_tools")]
        let applied_render_level = app
            .world
            .get_resource::<RenderSettings>()
            .copied()
            .unwrap_or_default()
            .level;
        Self {
            app,
            attributes,
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            proxy,
            listener,
            window: None,
            renderer: None,
            #[cfg(target_arch = "wasm32")]
            first_frame_submitted: false,
            #[cfg(target_arch = "wasm32")]
            pointer_lock: None,
            #[cfg(target_arch = "wasm32")]
            fullscreen: None,
            #[cfg(target_arch = "wasm32")]
            browser_escape: BrowserEscape::default(),
            last_frame: Instant::now(),
            presentation_clock: PresentationClock::default(),
            frame_errors: FrameErrorLog::default(),
            metrics: WindowMetrics {
                size: PhysicalSize::new(config.width, config.height),
                scale: 1.0,
            },
            pointer: WindowPointer::default(),
            focus: FocusPause::default(),
            frames: FrameRequests::default(),
            #[cfg(not(target_arch = "wasm32"))]
            pacer: FramePacer::new(None),
            #[cfg(not(target_arch = "wasm32"))]
            cursor_grab: CursorGrab::default(),
            #[cfg(not(target_arch = "wasm32"))]
            window_modes: None,
            #[cfg(not(target_arch = "wasm32"))]
            default_size: LogicalSize::new(config.width, config.height),
            display_clock: DisplayClock::new(Instant::now()),
            #[cfg(feature = "live_tools")]
            rpc_server: None,
            #[cfg(feature = "live_tools")]
            applied_render_level,
            #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
            takes_own_steps: true,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn apply_desktop_cursor(&mut self) -> bool {
        let Some(window) = self.window.as_ref() else {
            return false;
        };
        self.cursor_grab.apply(
            self.app.world.resource_or_default::<Cursor>(),
            window.has_focus(),
            |mode| window.set_cursor_grab(mode),
            |visible| window.set_cursor_visible(visible),
        )
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn retry_desktop_cursor(&mut self) {
        let cursor = self.app.world.resource_or_default::<Cursor>();
        if cursor.state() == CursorState::Pending {
            cursor.try_lock_again();
            // Only a player press that starts a lock needs to be held back.
            if self.apply_desktop_cursor() {
                if let Some(input) = self.app.world.get_resource_mut::<InputState>() {
                    input.hold_back_next_frame();
                }
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn into_listener(self) -> L {
        self.listener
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
        #[cfg(not(target_arch = "wasm32"))]
        let start = WindowStart::of(self.app.world.resource_or_default::<DisplayControl>());
        #[cfg(not(target_arch = "wasm32"))]
        let attributes = start.attributes(
            self.attributes.clone(),
            self.default_size,
            event_loop.available_monitors(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        self.app
            .world
            .resource_or_default::<Cursor>()
            .use_window_host();
        #[cfg(target_arch = "wasm32")]
        let attributes = self.attributes.clone();
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("failed to create OS window"),
        );
        #[cfg(not(target_arch = "wasm32"))]
        let guard = StartGuard::new(
            self.app
                .world
                .resource_or_default::<Storage>()
                .side_file(StartGuard::FILE),
        );
        let display = self.app.world.resource_or_default::<DisplayControl>();
        #[cfg(target_arch = "wasm32")]
        display.use_page_host(page_display(
            self.fullscreen
                .as_ref()
                .is_some_and(WebFullscreen::is_permitted),
        ));
        #[cfg(not(target_arch = "wasm32"))]
        {
            let window = WinitDisplay::new(Arc::clone(&window), self.default_size);
            self.window_modes = Some(WindowModes::new(window, start.window_mode, guard, display));
        }
        self.metrics.scale = window.scale_factor();
        let size = window.inner_size();
        #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
        let forced = self
            .app
            .world
            .resource_or_default::<RenderSettings>()
            .level
            .forced();
        self.window = Some(window);
        #[cfg(target_arch = "wasm32")]
        self.sync_web_cursor();
        let initialized = self.resize(size);
        #[cfg(not(target_arch = "wasm32"))]
        let initialized = initialized.and_then(|()| self.apply_display_settings());
        if let Err(err) = initialized {
            self.handle_graphics_failure(event_loop, err);
            return;
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
        self.start_selected_renderer(event_loop, forced);
        #[cfg(all(target_arch = "wasm32", feature = "basic"))]
        self.start_canvas_renderer(event_loop);
    }

    /// Each way out of the event loop comes here: the close button, a quit of the scripts and an
    /// error.
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        #[cfg(not(target_arch = "wasm32"))]
        self.app
            .world
            .resource_or_default::<DisplayControl>()
            .window_lost();
        // winit panics if the system refuses the mode of the desktop, and a panic must not lose
        // a save.
        finish_last_saves(&mut self.app.world);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(modes) = &mut self.window_modes {
            modes.close();
        }
    }

    /// A hidden window draws no frame, and its display change must end in time too.
    #[cfg(not(target_arch = "wasm32"))]
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.advance_display_clock();
        let next = self.update_window_modes();
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {
        self.pointer.new_events();
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: HostEvent) {
        match event {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            HostEvent::RendererReady(Ok(renderer)) => {
                self.install_renderer(event_loop, ActiveRenderer::Gpu(renderer));
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            HostEvent::RendererReady(Err(err)) => {
                self.handle_graphics_failure(event_loop, err.into());
            }
            // A hidden window draws no frames, so the host answers each request when it comes.
            #[cfg(feature = "live_tools")]
            HostEvent::RpcRequest => self.answer_rpc_requests(event_loop),
            #[cfg(target_arch = "wasm32")]
            HostEvent::FullscreenChanged => {
                self.advance_display_clock();
                self.sync_web_fullscreen();
            }
            #[cfg(target_arch = "wasm32")]
            HostEvent::FullscreenRefused => {
                self.app
                    .world
                    .resource_or_default::<DisplayControl>()
                    .mode_refused();
                self.sync_web_fullscreen();
            }
            #[cfg(target_arch = "wasm32")]
            HostEvent::Stop => event_loop.exit(),
            #[cfg(target_arch = "wasm32")]
            HostEvent::PointerLock(change) => {
                change.apply(self.app.world.resource_or_default::<Cursor>());
                if self.browser_escape.changed(change) {
                    if let Some(input) = self.app.world.get_resource_mut::<InputState>() {
                        input.set_key(phi_input::KeyCode::Escape, true);
                        input.set_key(phi_input::KeyCode::Escape, false);
                    }
                }
                self.sync_web_cursor();
            }
            #[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
            HostEvent::RunTestHook(hook) => {
                self.advance_display_clock();
                let renderer = self
                    .renderer
                    .as_mut()
                    .expect("a page gets the game handle when the renderer is ready");
                let frame = self.app.world.resource_or_default::<phi_core::Time>().frame;
                hook(&mut self.app, renderer);
                if self.app.world.resource_or_default::<phi_core::Time>().frame != frame {
                    self.browser_escape.end_frame();
                }
                self.sync_web_cursor();
                self.sync_web_fullscreen();
            }
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        mouse_motion(&mut self.app.world, event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                #[cfg(not(target_arch = "wasm32"))]
                self.with_window_modes(|modes, display| {
                    modes.follow_window(display, Instant::now());
                    modes.window_changed(display);
                });
                if let Err(err) = self.resize(new_size) {
                    self.handle_graphics_failure(event_loop, err);
                }
            }
            // docs/RENDERING.md (High-Density Displays) gives the reason that the renderer waits
            // for the Resized event.
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::ScaleFactorChanged {
                scale_factor,
                inner_size_writer,
            } => {
                self.use_scale(scale_factor);
                self.give_size_at_new_scale(scale_factor, inner_size_writer);
                self.with_window_modes(WindowModes::read_monitors);
            }
            #[cfg(target_arch = "wasm32")]
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => self.use_scale(scale_factor),
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::Moved(_) => self.with_window_modes(WindowModes::window_changed),
            WindowEvent::Focused(focused) => {
                self.focus.set_focused(&mut self.app.world, focused);
                if focused {
                    self.pointer.expect_place();
                }
                #[cfg(not(target_arch = "wasm32"))]
                if !focused {
                    self.apply_desktop_cursor();
                }
                #[cfg(target_arch = "wasm32")]
                if !focused {
                    self.release_web_cursor();
                }
            }
            WindowEvent::Occluded(occluded) => {
                self.focus.set_visible(&mut self.app.world, !occluded);
                #[cfg(not(target_arch = "wasm32"))]
                if occluded {
                    self.apply_desktop_cursor();
                }
                #[cfg(target_arch = "wasm32")]
                if occluded {
                    self.release_web_cursor();
                }
                let restored = self
                    .window
                    .as_ref()
                    .is_some_and(|window| self.frames.set_visible(!occluded, window.as_ref()));
                if restored {
                    self.reset_frame_clock();
                }
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                let pressed = event.state == ElementState::Pressed;
                #[cfg(target_arch = "wasm32")]
                if pressed && !event.repeat && !is_synthetic {
                    resume_audio(&mut self.app.world);
                }
                if let PhysicalKey::Code(code) = event.physical_key {
                    #[cfg(target_arch = "wasm32")]
                    if code == winit::keyboard::KeyCode::Escape
                        && self.browser_escape.drops_escape()
                    {
                        return;
                    }
                    key_input(
                        &mut self.app.world,
                        code,
                        pressed,
                        event.repeat,
                        is_synthetic,
                    );
                    #[cfg(target_arch = "wasm32")]
                    if pressed
                        && !event.repeat
                        && !is_synthetic
                        && code != winit::keyboard::KeyCode::Escape
                    {
                        self.hold_back_pending_web_input();
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    let real_press = pressed && !event.repeat && !is_synthetic;
                    #[cfg(not(target_arch = "wasm32"))]
                    if real_press && code != winit::keyboard::KeyCode::Escape {
                        self.retry_desktop_cursor();
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    if real_press && code == winit::keyboard::KeyCode::Escape {
                        self.apply_desktop_cursor();
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = state == ElementState::Pressed;
                #[cfg(target_arch = "wasm32")]
                if pressed {
                    resume_audio(&mut self.app.world);
                }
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
                #[cfg(target_arch = "wasm32")]
                if pressed {
                    self.hold_back_pending_web_input();
                }
                #[cfg(not(target_arch = "wasm32"))]
                if pressed {
                    self.retry_desktop_cursor();
                }
            }
            WindowEvent::CursorEntered { .. } => self.pointer.expect_place(),
            WindowEvent::CursorLeft { .. } => self.pointer.left(),
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer
                    .cursor_moved(&mut self.app.world, position, self.metrics.size);
            }
            WindowEvent::RedrawRequested if self.renderer.is_some() => {
                #[cfg(not(target_arch = "wasm32"))]
                if let Err(err) = self.pace_frame() {
                    self.handle_graphics_failure(event_loop, err);
                    return;
                }
                let now = Instant::now();
                let interval = now - self.last_frame;
                let dt = interval
                    .as_secs_f32()
                    .clamp(0.001, FrameLimit::LONGEST_FRAME_SECONDS);
                self.last_frame = now;
                #[cfg(feature = "live_tools")]
                self.answer_requests();
                #[cfg(feature = "live_tools")]
                if self.apply_render_level(event_loop) {
                    return;
                }
                let takes_own_steps = self.takes_own_steps();
                // The next renderer can reuse the page's script runtime only before it steps.
                #[cfg(target_arch = "wasm32")]
                let takes_own_steps = takes_own_steps && self.first_frame_submitted;
                if takes_own_steps {
                    #[cfg(target_arch = "wasm32")]
                    self.advance_display_clock();
                    self.app.tick(dt);
                    #[cfg(not(target_arch = "wasm32"))]
                    self.apply_desktop_cursor();
                    #[cfg(target_arch = "wasm32")]
                    self.browser_escape.end_frame();
                    #[cfg(target_arch = "wasm32")]
                    self.sync_web_cursor();
                    #[cfg(target_arch = "wasm32")]
                    self.sync_web_fullscreen();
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
                    let drawn = with_frame(&mut self.app.world, |frame, fonts| {
                        let update_work = now.elapsed();
                        renderer
                            .present_frame_timed(frame, fonts)
                            .map(|(outcome, draw_work)| (outcome, update_work + draw_work))
                    });
                    match drawn {
                        Ok((outcome, cpu_work)) => {
                            self.frame_errors.clear();
                            self.app.world.insert_resource(renderer.material_states());
                            if let Some((interval, cpu_time)) =
                                self.presentation_clock
                                    .sample(outcome, Instant::now(), cpu_work)
                            {
                                renderer.record_frame_timing(interval, cpu_time);
                                self.app.world.insert_resource(renderer.stats());
                            }
                            #[cfg(target_arch = "wasm32")]
                            if outcome == FramePresentation::Submitted
                                && !self.first_frame_submitted
                            {
                                self.first_frame_submitted = true;
                                self.listener.started();
                            }
                        }
                        Err(err) => {
                            let fatal = match &err {
                                // wgpu reports Lost after the WebGPU canvas rejects configuration.
                                #[cfg(all(target_arch = "wasm32", feature = "webgpu"))]
                                HostError::Graphics(RenderError::NoSurfaceFrame(
                                    SurfaceFrameError::Lost,
                                )) => !self.first_frame_submitted,
                                #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
                                HostError::Graphics(error) => matches!(
                                    error,
                                    RenderError::DeviceLost(_)
                                        | RenderError::SurfaceConfiguration(_)
                                        | RenderError::GpuValidation(_)
                                        | RenderError::GpuInternal(_)
                                        | RenderError::GpuOutOfMemory(_)
                                ),
                                #[cfg(any(not(target_arch = "wasm32"), feature = "basic"))]
                                HostError::CpuGraphics(_) => true,
                                _ => false,
                            };
                            if fatal {
                                self.handle_graphics_failure(event_loop, err);
                                return;
                            }
                            self.frame_errors.report(&err);
                        }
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

    fn reset_frame_clock(&mut self) {
        self.last_frame = Instant::now();
        self.presentation_clock.reset();
    }

    fn advance_display_clock(&mut self) {
        self.display_clock.advance(
            Instant::now(),
            self.app.world.resource_or_default::<DisplayControl>(),
        );
    }

    fn use_scale(&mut self, scale: f64) {
        self.metrics = self.metrics.with_scale(scale);
        self.metrics
            .apply_to(self.app.world.resource_or_default::<UiViewport>());
    }

    /// Gives the renderer the size of the window in physical pixels, so that the picture is
    /// sharp at each display scale. Gives the interface the size and the display scale.
    fn resize(&mut self, size: PhysicalSize<u32>) -> Result<(), HostError> {
        let restored = self.window.as_ref().is_some_and(|window| {
            self.frames
                .set_size(size.width, size.height, window.as_ref())
        });
        if restored {
            self.reset_frame_clock();
        }
        self.metrics = self.metrics.with_size(size);
        self.metrics
            .apply_to(self.app.world.resource_or_default::<UiViewport>());
        self.pointer.resized(&mut self.app.world, size);
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.resize(size.width, size.height)?;
        }
        Ok(())
    }

    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    fn start_selected_renderer(
        &mut self,
        _event_loop: &ActiveEventLoop,
        forced: Option<RenderLevel>,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        if forced == Some(RenderLevel::Basic) {
            self.start_cpu_renderer(_event_loop);
            return;
        }
        if let Some(window) = self.window.as_ref() {
            start_renderer(Arc::clone(window), self.proxy.clone(), forced);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn start_cpu_renderer(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        match CpuWindowRenderer::new(Arc::clone(window)) {
            Ok(renderer) => {
                tracing::info!("Started Basic software renderer");
                self.install_renderer(event_loop, ActiveRenderer::Cpu(Box::new(renderer)));
            }
            Err(error) => {
                self.listener.failed(error.into());
                event_loop.exit();
            }
        }
    }

    #[cfg(all(target_arch = "wasm32", feature = "basic"))]
    fn start_canvas_renderer(&mut self, event_loop: &ActiveEventLoop) {
        let canvas = self.window.as_ref().and_then(|window| window.canvas());
        let renderer = canvas
            .ok_or_else(|| CpuRenderError::Present("the window has no canvas".to_owned()))
            .and_then(CpuCanvasRenderer::new);
        match renderer {
            Ok(renderer) => {
                self.install_renderer(event_loop, ActiveRenderer::Cpu(Box::new(renderer)));
            }
            Err(error) => self.handle_graphics_failure(event_loop, error.into()),
        }
    }

    fn install_renderer(&mut self, _event_loop: &ActiveEventLoop, mut renderer: ActiveRenderer) {
        // The window can change size while the GPU device starts.
        let resized = renderer.resize(self.metrics.size.width, self.metrics.size.height);
        self.renderer = Some(renderer);
        if let Err(error) = resized {
            self.handle_graphics_failure(_event_loop, error);
            return;
        }
        if let Some(renderer) = self.renderer.as_ref() {
            let stats = renderer.stats();
            self.app.world.insert_resource(RenderInfo {
                level: stats.level,
                adapter: stats.adapter.clone(),
            });
            self.app.world.insert_resource(stats);
            self.app.world.insert_resource(renderer.material_states());
        }
        self.reset_frame_clock();
        if let Some(window) = self.window.as_ref() {
            self.frames.next_frame(window.as_ref());
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.listener.started();
        #[cfg(feature = "live_tools")]
        self.answer_rpc_requests(_event_loop);
    }

    fn handle_graphics_failure(&mut self, event_loop: &ActiveEventLoop, error: HostError) {
        #[cfg(not(target_arch = "wasm32"))]
        if let HostError::Graphics(gpu_error) = &error {
            if let (Some(renderer), Some(window)) = (self.renderer.as_ref(), self.window.as_ref()) {
                if renderer.can_fallback_to_opengl(gpu_error) {
                    tracing::warn!(%error, "Primary rendering backend failed; trying OpenGL");
                    let window = Arc::clone(window);
                    self.renderer.take();
                    start_opengl_renderer(window, self.proxy.clone());
                    return;
                }
            }
            if gpu_error.can_fallback_to_cpu() && self.window.is_some() {
                tracing::warn!(%error, "GPU unavailable; trying Basic");
                self.renderer.take();
                self.start_cpu_renderer(event_loop);
                return;
            }
        }
        self.listener.failed(error);
        event_loop.exit();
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
        self.answer_requests();
        if quit_requested(&self.app.world) {
            event_loop.exit();
        } else {
            self.apply_render_level(event_loop);
        }
    }

    fn answer_requests(&mut self) {
        if let Some(rpc) = self.rpc_server.as_mut() {
            answer_requests(rpc, &mut self.app, &mut self.display_clock, Instant::now);
        }
    }

    /// A new level needs a new device with its own limits.
    fn apply_render_level(&mut self, event_loop: &ActiveEventLoop) -> bool {
        let requested = self.app.world.resource_or_default::<RenderSettings>().level;
        if requested == self.applied_render_level {
            return false;
        }
        if self.window.is_none() {
            return false;
        }
        self.renderer.take();
        self.applied_render_level = requested;
        self.start_selected_renderer(event_loop, requested.forced());
        true
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<L: HostListener> WindowedHost<L> {
    fn with_window_modes(
        &mut self,
        change: impl FnOnce(&mut WindowModes<WinitDisplay>, &mut DisplayControl),
    ) {
        if let Some(modes) = &mut self.window_modes {
            change(modes, self.app.world.resource_or_default());
        }
    }

    fn give_size_at_new_scale(&self, scale: f64, mut writer: InnerSizeWriter) {
        let modes = self.window_modes.as_ref();
        let size = modes.and_then(|modes| modes.size_at_new_scale(scale, Instant::now()));
        let Some(WindowSize { width, height }) = size else {
            return;
        };
        if let Err(error) = writer.request_inner_size(PhysicalSize::new(width, height)) {
            tracing::warn!(%error, "The window cannot keep its size at the new display scale");
        }
    }

    /// Gives the time of the next update that a window with no frames needs.
    ///
    /// Only one call in each iteration of the event loop is correct. The check of a mode change
    /// needs the events that come between two calls.
    fn update_window_modes(&mut self) -> Option<Instant> {
        // Windows runs the first update before the renderer is ready and before the first frame.
        // A slow first frame must not have the file of `StartGuard` on the disk.
        self.renderer.as_ref()?;
        let modes = self.window_modes.as_mut()?;
        let display = self.app.world.resource_or_default();
        modes.update(display, Instant::now);
        modes.next_update(display, Instant::now())
    }

    fn pace_frame(&mut self) -> Result<(), HostError> {
        self.advance_display_clock();
        self.apply_display_settings()?;
        self.pacer.wait();
        Ok(())
    }

    /// Applies the settings of the frames. Each part changes only for a new value.
    fn apply_display_settings(&mut self) -> Result<(), HostError> {
        let display = self.app.world.resource_or_default::<DisplayControl>();
        let settings = display.current().settings;
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.set_vsync(settings.vsync)?;
        }
        let software_refresh = if settings.vsync
            && self
                .renderer
                .as_ref()
                .is_some_and(|renderer| renderer.level() == RenderLevel::Basic)
        {
            self.window
                .as_ref()
                .and_then(|window| window.current_monitor())
                .and_then(|monitor| monitor.refresh_rate_millihertz())
                .and_then(NonZeroU32::new)
                .or(NonZeroU32::new(60_000))
        } else {
            None
        };
        self.pacer
            .set_limit(settings.frame_limit.per_second(), software_refresh);
        Ok(())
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

#[cfg(target_arch = "wasm32")]
impl<L: HostListener> WindowedHost<L> {
    pub(crate) fn use_web_pointer_lock(&mut self, pointer_lock: WebPointerLock) {
        self.app
            .world
            .resource_or_default::<Cursor>()
            .use_window_host();
        self.pointer_lock = Some(pointer_lock);
    }

    pub(crate) fn use_web_fullscreen(&mut self, fullscreen: WebFullscreen) {
        self.fullscreen = Some(fullscreen);
    }

    fn sync_web_fullscreen(&mut self) {
        if let Some(fullscreen) = &self.fullscreen {
            sync_fullscreen(self.app.world.resource_or_default(), fullscreen);
        }
    }

    fn sync_web_cursor(&mut self) {
        if let (Some(pointer_lock), Some(window)) = (&mut self.pointer_lock, &self.window) {
            pointer_lock.sync(self.app.world.resource_or_default::<Cursor>(), window);
        }
    }

    fn hold_back_pending_web_input(&mut self) {
        if self.app.world.resource_or_default::<Cursor>().state() == CursorState::Pending {
            if let Some(input) = self.app.world.get_resource_mut::<InputState>() {
                input.hold_back_next_frame();
            }
        }
    }

    fn release_web_cursor(&mut self) {
        if let Some(pointer_lock) = &self.pointer_lock {
            pointer_lock.release();
            self.app.world.resource_or_default::<Cursor>().lock_ended();
        }
    }
}
