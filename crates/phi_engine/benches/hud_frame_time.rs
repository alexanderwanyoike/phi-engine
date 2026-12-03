//! Measures the CPU time of the interface work for the Lampwarden HUD in each frame: the layout,
//! the text shaping and the draw list. It fails when the median frame is above the limit.
//!
//! Run it with `cargo bench -p phi_engine --bench hud_frame_time`. The bench profile is an
//! optimised build, as a shipped game is. A median of many frames after a warm-up ignores the
//! frames that the operating system interrupts, so one slow frame on a shared CI computer
//! cannot fail the check. The time of each round shows the noise between rounds.

use std::hint::black_box;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use phi_engine::core::{App, Entity, Name, Transform3D, Vec3, World};
use phi_engine::input::GamepadBackend;
use phi_engine::scene::ScriptComponents;
use phi_engine::script::ScriptRuntime;
use phi_engine::ui::{ElementProps, UiDrawList, UiFocus, UiFonts, UiLayout, UiTree, UiViewport};
use phi_engine::{LoadedProject, ReplayInput};

/// The approved limit for the median frame on the CI computer.
const LIMIT: Duration = Duration::from_micros(500);
const WARM_UP_FRAMES: usize = 120;
const ROUNDS: usize = 5;
const FRAMES_IN_A_ROUND: usize = 240;
const GAME_SCENE: &str = "scenes/main.scene.json";
/// The warden stops this near the lamp, so the prompt of the lamp is on the screen.
const LAMP_REACH: f32 = 1.4;

fn main() -> ExitCode {
    let mut app = lampwarden_without_glooms();
    let mut controls = ReplayInput::default();
    controls.actions.insert("light".to_owned(), true);
    for _ in 0..WARM_UP_FRAMES {
        step(&mut app, &mut controls);
    }
    assert!(
        shows_text(app.world.get_resource::<UiTree>().unwrap(), "Night 1 of 3"),
        "the HUD is not on the screen"
    );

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
    let project_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden");
    let mut project = LoadedProject::load(project_dir).expect("the project loads");
    project.manifest.project.entry_scene = GAME_SCENE.to_owned();
    let mut app = project.build_app(true).expect("the scene loads");
    // The gamepads of the computer must not move the warden.
    app.world.remove_resource::<GamepadBackend>();
    let entities: Vec<Entity> = app
        .world
        .query::<ScriptComponents>()
        .into_iter()
        .map(|(entity, _)| entity)
        .collect();
    for entity in entities {
        let scripts = app
            .world
            .get_component_mut::<ScriptComponents>(entity)
            .unwrap();
        for night in scripts.0.iter_mut().filter(|s| s.component == "Night") {
            night.props.insert("glooms".to_owned(), 0.into());
            night
                .props
                .insert("extraGloomsEachNight".to_owned(), 0.into());
        }
    }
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
    controls.step_fixed(app);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.last_error().is_none(), "{:?}", runtime.last_error());
}

fn position(world: &World, name: &str) -> Vec3 {
    let entity = world
        .query::<Name>()
        .into_iter()
        .find_map(|(entity, found)| (found.0 == name).then_some(entity))
        .unwrap_or_else(|| panic!("the scene has no entity named {name}"));
    world.get_component::<Transform3D>(entity).unwrap().position
}

/// The time of a full layout and draw list of the interface of this frame. A new layout does
/// all the work, as the UI plugin does in each frame where an element changed. In Lampwarden
/// that is each frame, because the oil bar moves.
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

fn shows_text(tree: &UiTree, content: &str) -> bool {
    let mut open: Vec<_> = tree
        .layers()
        .filter(|(_, layer)| layer.visible)
        .map(|(id, _)| id)
        .collect();
    while let Some(id) = open.pop() {
        if matches!(&tree.get(id).unwrap().props, ElementProps::Text(text) if text.content == content)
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
