//! Plays Neon Survivors without a window.

mod arena;
mod audio;
mod bodies;
mod follow;
mod hits;
mod menu;
mod saves;
mod sensors;
#[path = "../support/styled_text.rs"]
mod styled_text;
mod vibration;
#[path = "../support/visible_elements.rs"]
mod visible_elements;

use std::path::{Path, PathBuf};

use phi_core::{App, Entity, Name, Tag, Time, World};
use phi_engine::asset::step_frames_after_held_loads;
use phi_engine::scene::ScriptComponents;
use phi_engine::{LoadedProject, RunOptions};
use phi_script::ScriptRuntime;
use serde_json::json;
use styled_text::styled_text;

const FRAME: f32 = 1.0 / 60.0;

fn project_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/neon_survivors")
}

/// The game before its first frame.
fn build() -> App {
    LoadedProject::load(project_dir())
        .expect("the project loads")
        .build_app(true)
        .expect("the scene loads")
}

fn start() -> App {
    let mut app = build();
    app.startup();
    app
}

/// Starts the game and waits until its files are ready, so the game time runs.
fn start_after_loads() -> App {
    wait_for_loads(start())
}

/// Starts the game with the settings and the saves of this folder, as `phi run --saves` does,
/// and waits until its files are ready.
fn start_with_files_in(folder: &Path) -> App {
    let options = RunOptions {
        level: None,
        saves: Some(folder.to_owned()),
    };
    let mut app = LoadedProject::load(project_dir())
        .expect("the project loads")
        .build_headless_app(&options)
        .expect("the scene loads");
    app.startup();
    wait_for_loads(app)
}

fn wait_for_loads(mut app: App) -> App {
    // The player preloads an effect in its first frame, and the game time stands still until
    // the file is ready, so the second frame waits for it.
    step_frames_after_held_loads(&mut app, 2, FRAME).unwrap();
    let paused = app.world.get_resource::<Time>().unwrap().paused;
    assert_eq!(paused, None, "the game runs after its loads");
    app
}

/// The frames of `seconds` of game time.
fn frames(seconds: f32) -> u32 {
    (seconds / FRAME).round() as u32
}

fn run_for(app: &mut App, seconds: f32) {
    app.step_frames(frames(seconds), FRAME);
}

/// The first hit empties the shield, because a player with no input can keep the shield of the
/// game for more than five minutes. At level 2, the hit comes before the next level up, which also
/// saves the score.
const ONE_HIT: Player = Player {
    max_hp: 1,
    level: 2,
};
/// The shield of this player is never empty.
const STRONG: Player = Player {
    max_hp: 1000,
    level: 1,
};

struct Player {
    max_hp: u32,
    level: u32,
}

/// Gives the player of the next start a shield and a level.
fn set_player(app: &mut App, player: Player) {
    let entity = entity_named(app, "Player");
    let scripts = app.world.get_component_mut::<ScriptComponents>(entity);
    let controller = &mut scripts.unwrap().0[0];
    assert_eq!(controller.component, "PlayerController");
    let props = [("maxHp", player.max_hp), ("level", player.level)];
    let props = props.map(|(name, value)| (name.to_owned(), json!(value)));
    controller.props.extend(props);
}

fn entity_named(app: &App, wanted: &str) -> Entity {
    let names = app.world.query::<Name>();
    let (entity, _) = names
        .into_iter()
        .find(|(_, name)| name.0 == wanted)
        .unwrap_or_else(|| panic!("no entity {wanted}"));
    entity
}

fn assert_no_script_error(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

/// The number after `label` in the HUD.
fn shown(app: &App, label: &str) -> u32 {
    let (text, _) = styled_text(app, &format!("{label} ")).unwrap_or_else(|| panic!("no {label}"));
    text.content[label.len() + 1..].parse().unwrap()
}

fn tagged(world: &World, wanted: &str) -> Vec<Entity> {
    world
        .query::<Tag>()
        .into_iter()
        .filter(|(_, tag)| tag.0 == wanted)
        .map(|(entity, _)| entity)
        .collect()
}
