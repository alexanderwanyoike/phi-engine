//! Measures the CPU time of whole frames of the example games and of a stress scene, headless.
//! It reports fps and a checksum of all transforms, so two branches can be compared on the same
//! computer: the fps shows the gain, and an equal checksum shows that the game did the same.
//!
//! Run it with `cargo bench -p phi_engine --bench frame_time`. Give a scene name to run only
//! that scene, for example `cargo bench -p phi_engine --bench frame_time -- stress_1000`.
//! A median of many frames after a warm-up ignores the frames that the operating system
//! interrupts. The bench has no limit: it measures, and the PR of a change reports the result.

#[path = "frame_time/scenes.rs"]
mod scenes;

use std::process::ExitCode;
use std::time::{Duration, Instant};

use phi_engine::ReplayInput;

use scenes::{scenes, step, transform_checksum};

/// Lets the scripts start and the first spawns happen before the measurement.
const WARM_UP_FRAMES: usize = 120;
const FRAMES: usize = 600;

fn main() -> ExitCode {
    let only: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .collect();
    let scenes = scenes();
    if let Some(unknown) = only
        .iter()
        .find(|name| !scenes.iter().any(|scene| scene.name == name.as_str()))
    {
        let names: Vec<_> = scenes.iter().map(|scene| scene.name).collect();
        eprintln!("The bench has no scene {unknown}. The scenes are {names:?}.");
        return ExitCode::FAILURE;
    }
    println!(
        "{:<20} {:>8} {:>10} {:>12} {:>9}  checksum",
        "scene", "entities", "median fps", "90th pct fps", "median"
    );
    for scene in scenes {
        if !only.is_empty() && !only.iter().any(|name| name == scene.name) {
            continue;
        }
        let mut app = (scene.app)();
        let controls = ReplayInput::default();
        for _ in 0..WARM_UP_FRAMES {
            step(&mut app, &controls);
        }
        let mut frames: Vec<Duration> = (0..FRAMES)
            .map(|_| {
                let start = Instant::now();
                step(&mut app, &controls);
                start.elapsed()
            })
            .collect();
        frames.sort_unstable();
        let median = percentile(&frames, 0.5);
        println!(
            "{:<20} {:>8} {:>10.0} {:>12.0} {:>9.2?}  {:016x}",
            scene.name,
            app.world.entities().len(),
            fps(median),
            fps(percentile(&frames, 0.9)),
            median,
            transform_checksum(&app.world),
        );
    }
    ExitCode::SUCCESS
}

fn fps(frame: Duration) -> f64 {
    1.0 / frame.as_secs_f64()
}

/// A percentile of times that are in order.
fn percentile(sorted: &[Duration], fraction: f64) -> Duration {
    let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    sorted[index]
}
