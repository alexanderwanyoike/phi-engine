use std::sync::Arc;
use std::time::Instant;

use phi_audio::AudioStats;
use phi_core::{App, Vec2};
use phi_input::{InputState, KeyCode};
use phi_mcp::McpServer;
use phi_render::{HeadlessRenderer, WindowedRenderer};
use phi_rpc::{DEFAULT_RPC_ADDR, RpcTcpServer};
use phi_scene::{HudOverlay, PostProcessSettings};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode as WinitKey, PhysicalKey};
use winit::window::{Window, WindowId};

/// Configuration passed by games to `run_game(...)`.
pub struct GameConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    /// Local TCP address for the live JSON-RPC 2.0 server (`None` disables live RPC).
    pub rpc_addr: Option<String>,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            title: "Phi Engine".to_string(),
            width: 1280,
            height: 720,
            rpc_addr: Some(DEFAULT_RPC_ADDR.to_string()),
        }
    }
}

fn map_winit_key(code: WinitKey) -> Option<KeyCode> {
    match code {
        WinitKey::KeyW => Some(KeyCode::W),
        WinitKey::KeyA => Some(KeyCode::A),
        WinitKey::KeyS => Some(KeyCode::S),
        WinitKey::KeyD => Some(KeyCode::D),
        WinitKey::ArrowUp => Some(KeyCode::Up),
        WinitKey::ArrowDown => Some(KeyCode::Down),
        WinitKey::ArrowLeft => Some(KeyCode::Left),
        WinitKey::ArrowRight => Some(KeyCode::Right),
        WinitKey::Space => Some(KeyCode::Space),
        WinitKey::ShiftLeft | WinitKey::ShiftRight => Some(KeyCode::Shift),
        WinitKey::Enter => Some(KeyCode::Enter),
        WinitKey::Escape => Some(KeyCode::Escape),
        WinitKey::KeyR => Some(KeyCode::R),
        WinitKey::Equal => Some(KeyCode::Plus),
        WinitKey::Minus => Some(KeyCode::Minus),
        _ => None,
    }
}

struct WindowedHost {
    app: App,
    config: GameConfig,
    window: Option<Arc<Window>>,
    renderer: Option<WindowedRenderer>,
    rpc_server: Option<RpcTcpServer>,
    last_frame: Instant,
    window_size: (f32, f32),
}

impl WindowedHost {
    fn new(app: App, config: GameConfig) -> Self {
        let rpc_server = config.rpc_addr.as_deref().and_then(|addr| {
            match RpcTcpServer::bind(addr) {
                Ok(srv) => Some(srv),
                Err(err) => {
                    tracing::warn!(%err, addr, "Live RPC port busy; continuing without TCP RPC");
                    None
                }
            }
        });
        let w = config.width as f32;
        let h = config.height as f32;
        Self {
            app,
            config,
            window: None,
            renderer: None,
            rpc_server,
            last_frame: Instant::now(),
            window_size: (w, h),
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
        let renderer =
            WindowedRenderer::new(Arc::clone(&window)).expect("failed to initialize wgpu renderer");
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
                if let Some(input) = self.app.world.get_resource_mut::<InputState>() {
                    match button {
                        MouseButton::Left => input.mouse_left = pressed,
                        MouseButton::Right => input.mouse_right = pressed,
                        _ => {}
                    }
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

/// Initializes clean stderr logging (preserving clean stdout for `--mcp`).
pub fn init_logging() {
    let _ = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .try_init();
}

/// Standard zero-boilerplate runner supporting:
/// - Default: windowed interactive game + live local TCP JSON-RPC server (`--rpc-addr <addr>`)
/// - `--screenshot <path.png> [--frames N]`: deterministic headless HDR+Bloom PNG capture
/// - `--mcp`: embedded headless MCP JSON-RPC 2.0 server over stdio
pub fn run_game<B, S>(config: GameConfig, build_app: B, mut simulate_preview_frame: S)
where
    B: FnOnce(bool) -> App,
    S: FnMut(&mut App, u32),
{
    init_logging();

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--mcp") {
        let mut app = build_app(true);
        app.startup();
        let mut mcp = McpServer::new(config.width, config.height);
        tracing::info!("Running in headless MCP stdio mode");
        mcp.run_stdio(&mut app).expect("MCP stdio loop failed");
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--screenshot") {
        let out_path = args
            .get(pos + 1)
            .cloned()
            .unwrap_or_else(|| "phi_frame.png".to_string());
        let frames: u32 = args
            .iter()
            .position(|a| a == "--frames")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse().ok())
            .unwrap_or(95);

        let mut app = build_app(true);
        app.startup();
        for f in 0..frames {
            simulate_preview_frame(&mut app, f);
            app.tick(1.0 / 60.0);
        }

        let renderer = HeadlessRenderer::new(config.width, config.height)
            .expect("failed to initialize headless renderer");
        renderer
            .render_to_png(&app.world, &out_path)
            .expect("failed to render headless screenshot");
        let audio = app
            .world
            .get_resource::<AudioStats>()
            .cloned()
            .unwrap_or_default();
        tracing::info!(
            path = %out_path,
            width = config.width,
            height = config.height,
            entities = app.world.entity_count(),
            sounds_triggered = audio.total_played,
            "Rendered headless screenshot"
        );
        return;
    }

    let mut cfg = config;
    if let Some(pos) = args.iter().position(|a| a == "--rpc-addr") {
        if let Some(addr) = args.get(pos + 1) {
            cfg.rpc_addr = Some(addr.clone());
        }
    }

    let app = build_app(false);
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut host = WindowedHost::new(app, cfg);
    event_loop.run_app(&mut host).expect("event loop failed");
}
