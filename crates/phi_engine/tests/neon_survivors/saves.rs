//! The best score stays between two starts of the game.

use std::fs;
use std::path::Path;

use phi_core::{App, Name};
use phi_engine::asset::step_frames_after_held_loads;
use phi_engine::scene::ScriptComponents;
use phi_engine::storage::{Storage, StorageTarget};
use phi_script::ScriptRuntime;
use serde_json::{json, Value};

use crate::styled_text::styled_text;
use crate::{build, frames, FRAME};

const SAVE: &str = "saves/score/main.json";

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

/// A start of the game with this player and its saves in this folder.
fn start_in(folder: &Path, player: Player) -> App {
    let mut app = build();
    let path = folder.to_owned();
    let target = StorageTarget::GameFolder { path };
    app.insert_resource(Storage::open(target, "Neon Survivors"));
    set_player(&mut app, player);
    app.startup();
    // The game time stands still until the effect that the player preloads is ready.
    step_frames_after_held_loads(&mut app, 2, FRAME).unwrap();
    app
}

fn set_player(app: &mut App, player: Player) {
    let names = app.world.query::<Name>();
    let (entity, _) = names
        .into_iter()
        .find(|(_, name)| name.0 == "Player")
        .unwrap();
    let scripts = app.world.get_component_mut::<ScriptComponents>(entity);
    let controller = &mut scripts.unwrap().0[0];
    assert_eq!(controller.component, "PlayerController");
    let props = [("maxHp", player.max_hp), ("level", player.level)];
    let props = props.map(|(name, value)| (name.to_owned(), json!(value)));
    controller.props.extend(props);
}

/// The number after `label` in the HUD.
fn shown(app: &App, label: &str) -> u32 {
    let (text, _) = styled_text(app, &format!("{label} ")).unwrap_or_else(|| panic!("no {label}"));
    text.content[label.len() + 1..].parse().unwrap()
}

/// Runs the game with no input until the shield is empty, which halves the score. Gives the
/// score of the frame before.
fn play_until_the_shield_is_empty(app: &mut App) -> u32 {
    let mut score = shown(app, "Score");
    for _ in 0..frames(60.0) {
        app.step_frames(1, FRAME);
        let now = shown(app, "Score");
        if now < score {
            let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
            assert_eq!(runtime.first_error(), None);
            return score;
        }
        score = now;
    }
    panic!("the shield is not empty after 60 s: {score}");
}

/// Runs the game with no input until the player has level 2.
fn play_until_level_2(app: &mut App) {
    for _ in 0..frames(60.0) {
        app.step_frames(1, FRAME);
        if shown(app, "Level") == 2 {
            return;
        }
    }
    panic!("the player is not at level 2 after 60 s");
}

fn finish_saves(app: &mut App) {
    app.world.get_resource_mut::<Storage>().unwrap().finish();
}

fn saved_best(folder: &Path) -> Value {
    let text = fs::read_to_string(folder.join(SAVE)).expect("the save");
    serde_json::from_str::<Value>(&text).unwrap()["data"]["best"].clone()
}

#[test]
fn the_hud_shows_the_best_score_of_the_last_run() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = start_in(folder.path(), ONE_HIT);
    assert_eq!(shown(&app, "Best"), 0);

    let score = play_until_the_shield_is_empty(&mut app);

    let best = shown(&app, "Best");
    assert!(score > 0 && best >= score, "best {best}, score {score}");
    finish_saves(&mut app);
    drop(app);
    assert_eq!(shown(&start_in(folder.path(), ONE_HIT), "Best"), best);
}

#[test]
fn a_player_who_closes_the_game_keeps_the_score_of_the_last_level_up() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = start_in(folder.path(), STRONG);

    play_until_level_2(&mut app);

    let score = shown(&app, "Score");
    assert!(score > 0);
    assert_eq!(shown(&app, "Best"), score);
    finish_saves(&mut app);
    drop(app);
    assert_eq!(shown(&start_in(folder.path(), STRONG), "Best"), score);
}

#[test]
fn the_game_saves_only_a_new_record() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = start_in(folder.path(), ONE_HIT);
    let save = folder.path().join(SAVE);

    app.step_frames(frames(1.0), FRAME);
    finish_saves(&mut app);
    assert!(!save.exists(), "a save before the shield is empty");

    play_until_the_shield_is_empty(&mut app);
    finish_saves(&mut app);
    let best = shown(&app, "Best");
    assert_eq!(saved_best(folder.path()), best);

    // A game that saves in each frame would make the file again.
    fs::remove_file(&save).unwrap();
    app.step_frames(frames(0.5), FRAME);
    finish_saves(&mut app);
    assert_eq!(shown(&app, "Best"), best);
    assert!(
        !save.exists(),
        "a save with no level up and no empty shield"
    );
}

#[test]
fn a_lower_score_does_not_replace_the_best_score() {
    let folder = tempfile::tempdir().unwrap();
    let save = folder.path().join(SAVE);
    fs::create_dir_all(save.parent().unwrap()).unwrap();
    let record = json!({ "phi_save": 1, "version": 1, "data": { "best": 1_000_000 } });
    fs::write(&save, record.to_string()).unwrap();
    let mut app = start_in(folder.path(), ONE_HIT);

    play_until_the_shield_is_empty(&mut app);

    finish_saves(&mut app);
    assert_eq!(shown(&app, "Best"), 1_000_000);
    assert_eq!(fs::read_to_string(&save).unwrap(), record.to_string());
}
