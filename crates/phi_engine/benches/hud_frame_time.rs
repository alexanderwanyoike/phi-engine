//! Measures the CPU time of the largest interface work of a Lampwarden HUD frame: the layout,
//! the text shaping and the draw list. The glyph preparation of the renderer needs a GPU, so it
//! is not part of the measurement. It fails when the median frame is above the limit.
//!
//! Run it with `cargo bench -p phi_engine --bench hud_frame_time`. The bench profile is an
//! optimised build, as a shipped game is. A median of many frames after a warm-up ignores the
//! frames that the operating system interrupts, so one slow frame on a shared CI computer
//! cannot fail the check. The time of each round shows the noise between rounds.

#[path = "../tests/lampwarden/project.rs"]
mod project;

use std::hint::black_box;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use phi_engine::core::{App, Vec3, World};
use phi_engine::script::ScriptRuntime;
use phi_engine::ui::{ElementProps, UiDrawList, UiFocus, UiFonts, UiLayout, UiTree, UiViewport};
use phi_engine::{ReplayInput, RunOptions};

use project::{app_in, position, set_property, GAME_SCENE};

/// The approved limit for the median frame on the CI computer.
const LIMIT: Duration = Duration::from_micros(500);
/// The warden needs about 3 seconds to walk to the lamp.
const WARM_UP_FRAMES: usize = 240;
const ROUNDS: usize = 5;
const FRAMES_IN_A_ROUND: usize = 240;
/// The warden stops this near the lamp, so the prompt of the lamp is on the screen.
const LAMP_REACH: f32 = 1.4;

fn main() -> ExitCode {
    let mut app = lampwarden_without_glooms();
    let mut controls = ReplayInput::default();
    controls.actions.insert("light".to_owned(), true);
    for _ in 0..WARM_UP_FRAMES {
        step(&mut app, &mut controls);
    }
    check_hud_and_prompt(&app);

    let mut frames = Vec::with_capacity(ROUNDS * FRAMES_IN_A_ROUND);
    let mut round_medians = Vec::with_capacity(ROUNDS);
    for _ in 0..ROUNDS {
        let mut round = Vec::with_capacity(FRAMES_IN_A_ROUND);
        for _ in 0..FRAMES_IN_A_ROUND {
            step(&mut app, &mut controls);
            round.push(interface_work(&mut app.world));
        }
        frames.extend_from_slice(&round);
        round.sort_unstable();
        round_medians.push(percentile(&round, 0.5));
    }

    check_hud_and_prompt(&app);

    frames.sort_unstable();
    let median_frame = percentile(&frames, 0.5);
    let slowest_round = round_medians.iter().max().copied().unwrap_or_default();
    let fastest_round = round_medians.iter().min().copied().unwrap_or_default();
    println!("HUD interface work in each frame, {} frames:", frames.len());
    println!("  median {median_frame:?}, limit {LIMIT:?}");
    println!(
        "  90th percentile {:?}, slowest frame {:?}",
        percentile(&frames, 0.9),
        frames.last().copied().unwrap_or_default()
    );
    println!(
        "  median of each round {round_medians:?}, spread {:?}",
        slowest_round - fastest_round
    );
    if median_frame > LIMIT {
        eprintln!("The median frame {median_frame:?} is above the limit {LIMIT:?}.");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Lampwarden in the game scene with no Glooms, so that no loss replaces the HUD with a result
/// screen during the measurement.
fn lampwarden_without_glooms() -> App {
    let mut app = app_in(Some(GAME_SCENE), &RunOptions::default());
    set_property(&mut app, "Night", "glooms", 0.into());
    set_property(&mut app, "Night", "extraGloomsEachNight", 0.into());
    // A lamp that takes a minute to light keeps its prompt and the moving bar on the screen
    // for all the measurement.
    set_property(&mut app, "Lamp", "secondsToLight", 60.into());
    app.startup();
    app
}

/// Walks the warden to the lamp and advances the game by one frame.
fn step(app: &mut App, controls: &mut ReplayInput) {
    let offset = (position(&app.world, "Lamp2") - position(&app.world, "Warden")).with_y(0.0);
    let direction = if offset.length() > LAMP_REACH {
        offset.normalize()
    } else {
        Vec3::ZERO
    };
    controls.axes.insert("move_x".to_owned(), direction.x);
    controls
        .axes
        .insert("move_forward".to_owned(), -direction.z);
    controls
        .step_fixed(app)
        .expect("the replay assets finish loading");
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.last_error().is_none(), "{:?}", runtime.last_error());
}

/// The time of a full layout and draw list of the interface of this frame. A new layout does
/// all the work, as the UI plugin does in each frame where the size or place of an element can
/// change, for example when the text of the lamp count changes. A frame where only the oil bar
/// moves makes only a new draw list, so this is the largest interface work of a frame.
fn interface_work(world: &mut World) -> Duration {
    let mut fonts = world.remove_resource::<UiFonts>().unwrap();
    let tree = world.get_resource::<UiTree>().unwrap();
    let viewport = world.get_resource::<UiViewport>().unwrap();
    let focus = world.get_resource::<UiFocus>().and_then(UiFocus::focused);

    let start = Instant::now();
    let mut layout = UiLayout::default();
    layout.update(tree, viewport, &mut fonts);
    let draw_list = UiDrawList::build(tree, &layout, focus);
    let elapsed = start.elapsed();

    black_box(draw_list);
    world.insert_resource(fonts);
    elapsed
}

/// The measurement is of the full HUD: the status, the control help and the prompt of the lamp.
/// The prompt names the button of the last device, so only its start is checked.
fn check_hud_and_prompt(app: &App) {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    assert!(
        shows_text(tree, "Night 1 of 3"),
        "the HUD is not on the screen"
    );
    assert!(
        shows_text(tree, "Hold "),
        "the prompt of the lamp is not on the screen"
    );
}

/// True if a visible text starts with `start`.
fn shows_text(tree: &UiTree, start: &str) -> bool {
    let mut open: Vec<_> = tree
        .layers()
        .filter(|(_, layer)| layer.visible)
        .map(|(id, _)| id)
        .collect();
    while let Some(id) = open.pop() {
        if matches!(&tree.get(id).unwrap().props, ElementProps::Text(text) if text.content.starts_with(start))
        {
            return true;
        }
        open.extend(tree.children(id));
    }
    false
}

/// A percentile of times that are in order.
fn percentile(sorted: &[Duration], fraction: f64) -> Duration {
    let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    sorted[index]
}
