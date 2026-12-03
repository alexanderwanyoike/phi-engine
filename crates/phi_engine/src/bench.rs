//! SPIKE (renderer choice spike, never merged): `phi run <project> --bench <seconds>`.
//!
//! It plays a fixed input (Enter at 3 s to leave the title menu, then S held from 6 s, as
//! `yarn measure:web-frame --press Enter --hold KeyS` does on the web), and records each frame:
//! the CPU time of the engine tick and of the render commands, the GPU time of each pass from
//! timestamp queries (wgpu-profiler), and the interval between frames. The measured window
//! starts at 9 s. The result is one JSON object.
//!
//! Offscreen (default): the frames go to a texture, with at most two frames in flight, so the
//! interval is the fastest frame rate of the machine. With `--window`, the frames go to a real
//! window with the present mode of `PHI_SPIKE_PRESENT` (default AutoVsync), for the missed
//! refresh check.

use std::collections::VecDeque;
use std::path::Path;
use std::time::Instant;

use phi_core::App;
use phi_render::spike::{PassTimes, SubmissionIndex};
use phi_render::HeadlessRenderer;
use phi_ui::UiViewport;
use serde_json::{json, Value};
use winit::keyboard::KeyCode as WinitKey;

use crate::key_input::key_input;

const PRESS_AT_S: f64 = 3.0;
const HOLD_AT_S: f64 = 6.0;
pub(crate) const MEASURE_FROM_S: f64 = 9.0;
const FRAMES_IN_FLIGHT: usize = 2;

/// One frame of the measured run.
#[derive(Debug, Clone, Default)]
struct FrameSample {
    /// Seconds since the launch.
    at_s: f64,
    tick_ms: f64,
    render_ms: f64,
    interval_ms: f64,
}

/// Plays the input script and keeps every frame.
pub(crate) struct BenchRecorder {
    launch: Instant,
    seconds: f64,
    pressed: bool,
    released: bool,
    held: bool,
    frames: Vec<FrameSample>,
    passes: Vec<PassTimes>,
    systems: std::collections::BTreeMap<&'static str, Vec<f64>>,
    last_frame: Option<Instant>,
    first_frame_s: Option<f64>,
    pub(crate) renderer_init_ms: f64,
    info: Vec<(String, Value)>,
}

impl BenchRecorder {
    pub(crate) fn new(launch: Instant, seconds: f64) -> Self {
        Self {
            launch,
            seconds,
            pressed: false,
            released: false,
            held: false,
            frames: Vec::new(),
            passes: Vec::new(),
            systems: Default::default(),
            last_frame: None,
            first_frame_s: None,
            renderer_init_ms: 0.0,
            info: Vec::new(),
        }
    }

    pub(crate) fn note(&mut self, key: &str, value: Value) {
        self.info.push((key.to_owned(), value));
    }

    pub(crate) fn now_s(&self) -> f64 {
        self.launch.elapsed().as_secs_f64()
    }

    pub(crate) fn done(&self) -> bool {
        self.now_s() >= MEASURE_FROM_S + self.seconds
    }

    /// Gives the game the keys of the script for this moment.
    pub(crate) fn play_input(&mut self, app: &mut App) {
        let Some(first) = self.first_frame_s else {
            return;
        };
        let since = self.now_s() - first;
        if !self.pressed && since >= PRESS_AT_S {
            key_input(&mut app.world, WinitKey::Enter, true);
            self.pressed = true;
        } else if self.pressed && !self.released {
            key_input(&mut app.world, WinitKey::Enter, false);
            self.released = true;
        }
        // The default plays with no held key: the warden stays at the hearth, which refills the
        // lantern, so the night does not end in the run. PHI_SPIKE_HOLD=S holds S as the web
        // measurement of PR 47 did (the oil runs out after about 45 s).
        if !self.held && since >= HOLD_AT_S {
            if std::env::var("PHI_SPIKE_HOLD").as_deref() == Ok("S") {
                key_input(&mut app.world, WinitKey::KeyS, true);
            }
            self.held = true;
        }
    }

    pub(crate) fn frame(&mut self, start: Instant, tick_ms: f64, render_ms: f64) {
        let at_s = start.duration_since(self.launch).as_secs_f64();
        let interval_ms = self
            .last_frame
            .map_or(0.0, |last| start.duration_since(last).as_secs_f64() * 1000.0);
        self.last_frame = Some(start);
        if self.first_frame_s.is_none() {
            self.first_frame_s = Some(self.now_s());
        }
        let systems = phi_core::app::spike_system_times::take();
        if self.first_frame_s.is_some_and(|first| at_s >= first + MEASURE_FROM_S) {
            let mut frame: std::collections::BTreeMap<&'static str, f64> = Default::default();
            for (name, ms) in systems {
                *frame.entry(name).or_default() += ms;
            }
            for (name, ms) in frame {
                self.systems.entry(name).or_default().push(ms);
            }
        }
        self.frames.push(FrameSample {
            at_s,
            tick_ms,
            render_ms,
            interval_ms,
        });
    }

    pub(crate) fn pass_times(&mut self, times: PassTimes) {
        self.passes.push(times);
    }

    pub(crate) fn summary(&self) -> Value {
        let first = self.first_frame_s.unwrap_or(0.0);
        let measured: Vec<(usize, &FrameSample)> = self
            .frames
            .iter()
            .enumerate()
            .filter(|(_, frame)| frame.at_s >= first + MEASURE_FROM_S)
            .collect();
        let cpu: Vec<f64> = measured
            .iter()
            .map(|(_, f)| f.tick_ms + f.render_ms)
            .collect();
        let tick: Vec<f64> = measured.iter().map(|(_, f)| f.tick_ms).collect();
        let render: Vec<f64> = measured.iter().map(|(_, f)| f.render_ms).collect();
        let intervals: Vec<f64> = measured.iter().map(|(_, f)| f.interval_ms).collect();
        let median_interval = spread(&intervals)["median"].as_f64().unwrap_or(0.0);

        // The GPU results come in frame order, and the profiler keeps every frame while at most
        // four are pending, so result i belongs to frame i.
        let measured_passes: Vec<&PassTimes> = measured
            .iter()
            .filter_map(|(index, _)| self.passes.get(*index))
            .collect();
        let gpu: Vec<f64> = measured_passes.iter().filter_map(|p| p.total()).collect();
        let mut labels: Vec<String> = Vec::new();
        for times in &measured_passes {
            for (label, _) in &times.passes {
                if !labels.contains(label) {
                    labels.push(label.clone());
                }
            }
        }
        let per_pass: serde_json::Map<String, Value> = labels
            .iter()
            .map(|label| {
                let values: Vec<f64> = measured_passes
                    .iter()
                    .filter_map(|times| {
                        times
                            .passes
                            .iter()
                            .find(|(l, _)| l == label)
                            .map(|(_, ms)| *ms)
                    })
                    .collect();
                (label.clone(), spread(&values))
            })
            .collect();

        // Compile stalls: frames in the first 60 s after the first frame that take more than
        // twice the median interval of the measured window.
        let stall_limit = 2.0 * median_interval;
        let early: Vec<&FrameSample> = self
            .frames
            .iter()
            .skip(1)
            .filter(|f| f.at_s < first + 60.0)
            .collect();
        let stalls: Vec<Value> = early
            .iter()
            .filter(|f| f.interval_ms > stall_limit)
            .map(|f| json!({"at_s": round(f.at_s), "interval_ms": round(f.interval_ms)}))
            .collect();
        let refresh_ms = 1000.0 / 144.0;
        let missed_144 = intervals.iter().filter(|i| **i > 1.5 * refresh_ms).count();

        let mut out = json!({
            "launch_to_first_frame_ms": round(first * 1000.0),
            "renderer_init_ms": round(self.renderer_init_ms),
            "frames_total": self.frames.len(),
            "frames_measured": measured.len(),
            "gpu_frames_measured": gpu.len(),
            "fps_from_median_interval": if median_interval > 0.0 { round(1000.0 / median_interval) } else { 0.0 },
            "interval_ms": spread(&intervals),
            "cpu_ms": spread(&cpu),
            "cpu_tick_ms": spread(&tick),
            "cpu_render_ms": spread(&render),
            "gpu_ms": spread(&gpu),
            "gpu_pass_ms": per_pass,
            "early_frames_over_2x_median": stalls.len(),
            "early_stalls": stalls,
            "intervals_over_1_5x_144hz_refresh": missed_144,
            "load_average": std::fs::read_to_string("/proc/loadavg").unwrap_or_default().trim(),
        });
        let mut systems: Vec<(&str, f64, Value)> = self
            .systems
            .iter()
            .map(|(name, values)| {
                let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
                (*name, mean, spread(values))
            })
            .collect();
        systems.sort_by(|a, b| b.1.total_cmp(&a.1));
        out["cpu_systems_ms"] = Value::Array(
            systems
                .into_iter()
                .take(12)
                .map(|(name, _, spread)| json!({"system": name, "ms": spread}))
                .collect(),
        );
        for (key, value) in &self.info {
            out[key] = value.clone();
        }
        out
    }
}

fn round(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn spread(values: &[f64]) -> Value {
    if values.is_empty() {
        return Value::Null;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = |part: f64| sorted[((part * sorted.len() as f64) as usize).min(sorted.len() - 1)];
    json!({
        "median": round(at(0.5)),
        "p95": round(at(0.95)),
        "p99": round(at(0.99)),
        "worst": round(sorted[sorted.len() - 1]),
        "mean": round(sorted.iter().sum::<f64>() / sorted.len() as f64),
    })
}

pub(crate) fn write_result(result: &Value) {
    let text = serde_json::to_string_pretty(result).unwrap_or_default();
    match std::env::var("PHI_SPIKE_BENCH_OUT") {
        Ok(path) => {
            let _ = std::fs::write(&path, &text);
            tracing::info!(target: "phi_spike", %path, "spike: bench result written");
        }
        Err(_) => println!("{text}"),
    }
}

/// Runs the bench with an offscreen texture of the given size.
pub(crate) fn run_offscreen(
    mut app: App,
    launch: Instant,
    seconds: f64,
    (width, height): (u32, u32),
    screenshot: Option<&Path>,
) {
    app.world
        .resource_or_default::<UiViewport>()
        .resize(width, height, 1.0);
    app.startup();
    if std::env::var("PHI_SPIKE_CPU").is_ok() {
        run_offscreen_cpu(app, launch, seconds, (width, height));
        return;
    }
    let mut recorder = BenchRecorder::new(launch, seconds);
    let init_start = Instant::now();
    let mut renderer =
        HeadlessRenderer::new(width, height).expect("failed to initialize headless renderer");
    recorder.renderer_init_ms = init_start.elapsed().as_secs_f64() * 1000.0;
    recorder.note("mode", json!("offscreen"));
    recorder.note("size", json!([width, height]));

    let mut in_flight: VecDeque<SubmissionIndex> = VecDeque::new();
    let mut last = Instant::now();
    while !recorder.done() {
        let start = Instant::now();
        let dt = (start - last).as_secs_f32().clamp(0.001, 0.05);
        last = start;
        recorder.play_input(&mut app);
        app.tick(dt);
        let ticked = Instant::now();
        let submission = renderer.spike_render_frame(&mut app.world);
        let rendered = Instant::now();
        recorder.frame(
            start,
            (ticked - start).as_secs_f64() * 1000.0,
            (rendered - ticked).as_secs_f64() * 1000.0,
        );
        in_flight.push_back(submission);
        if in_flight.len() > FRAMES_IN_FLIGHT {
            if let Some(oldest) = in_flight.pop_front() {
                renderer.spike_wait(oldest);
            }
        }
        while let Some(times) = renderer.spike_pass_times() {
            recorder.pass_times(times);
        }
    }
    while let Some(oldest) = in_flight.pop_front() {
        renderer.spike_wait(oldest);
    }
    while let Some(times) = renderer.spike_pass_times() {
        recorder.pass_times(times);
    }
    phi_render::spike::save_pipeline_cache();
    if let Some(path) = screenshot {
        if let Err(error) = renderer.render_to_png(&mut app.world, path) {
            tracing::warn!(%error, "spike: no end screenshot");
        }
    }
    write_result(&recorder.summary());
}

/// The Basic level: the CPU renderer into memory, with no present. `PHI_SPIKE_CPU_SCALE`
/// gives the render scale, and `PHI_SPIKE_CPU_BLOOM=0` turns the bloom off.
fn run_offscreen_cpu(mut app: App, launch: Instant, seconds: f64, (width, height): (u32, u32)) {
    let scale: f32 = std::env::var("PHI_SPIKE_CPU_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    let (sw, sh) = (
        ((width as f32 * scale) as u32).max(1),
        ((height as f32 * scale) as u32).max(1),
    );
    let mut recorder = BenchRecorder::new(launch, seconds);
    let init_start = Instant::now();
    let mut renderer = phi_render::spike_cpu::CpuRenderer::new(sw, sh);
    renderer.bloom = std::env::var("PHI_SPIKE_CPU_BLOOM").as_deref() != Ok("0");
    recorder.renderer_init_ms = init_start.elapsed().as_secs_f64() * 1000.0;
    recorder.note("mode", json!("offscreen-cpu"));
    recorder.note("size", json!([sw, sh]));
    recorder.note("bloom", json!(renderer.bloom));
    let mut last = Instant::now();
    let mut triangles = 0;
    while !recorder.done() {
        let start = Instant::now();
        let dt = (start - last).as_secs_f32().clamp(0.001, 0.05);
        last = start;
        recorder.play_input(&mut app);
        app.tick(dt);
        let ticked = Instant::now();
        renderer.render(&mut app.world);
        let rendered = Instant::now();
        recorder.frame(
            start,
            (ticked - start).as_secs_f64() * 1000.0,
            (rendered - ticked).as_secs_f64() * 1000.0,
        );
        recorder.pass_times(PassTimes::from_cpu(&renderer.times));
        triangles = renderer.times.triangles;
    }
    recorder.note("triangles", json!(triangles));
    if let Ok(path) = std::env::var("PHI_SPIKE_CPU_SHOT") {
        let mut rgba = Vec::new();
        renderer.rgba(&mut rgba);
        if let Some(image) = image::RgbaImage::from_raw(sw, sh, rgba) {
            let _ = image.save(path);
        }
    }
    write_result(&recorder.summary());
}
