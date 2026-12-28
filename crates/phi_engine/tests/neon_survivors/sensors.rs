//! The hits, the pickups and the contact damage of Neon Survivors, in arranged places.

use std::collections::HashSet;

use phi_audio::{AudioMixer, SoundId};
use phi_core::{App, Entity, Name, Stage, Tag, Transform2D, Vec2, World};
use phi_engine::asset::AssetServer;
use phi_engine::scene::{
    Body, BodyKind, Collider2D, ColliderShape2D, ScriptAttachment, ScriptComponents,
};
use phi_input::{InputState, Vibration};
use serde_json::json;

use crate::{
    assert_no_script_error, build, frames, set_player, shown, tagged, wait_for_loads, FRAME, STRONG,
};

const EXPLOSION: &str = "assets/sounds/explosion.wav";

/// The time of immunity after an accepted hit.
const IMMUNITY: f32 = 1.0;

/// Far from the arena, where no enemy and no bolt can touch the player.
const AWAY: Vec2 = Vec2::splat(100.0);

/// Where the test puts the enemies and the bolts before each frame.
#[derive(Default)]
struct Arrangement {
    /// These enemies stay at `spot`. The other enemies stay away.
    held: Vec<Entity>,
    /// `None` puts the held enemies on the player.
    spot: Option<Vec2>,
    /// Moves away each bolt of the player, so no bolt hits.
    bolts_away: bool,
    /// The bolts of the test, which stay where they are.
    own_bolts: HashSet<Entity>,
}

fn named(world: &World, names: &[&str]) -> Vec<Entity> {
    world
        .query::<Name>()
        .into_iter()
        .filter(|(_, name)| names.contains(&name.0.as_str()))
        .map(|(entity, _)| entity)
        .collect()
}

fn position(world: &World, entity: Entity) -> Vec2 {
    world.get_component::<Transform2D>(entity).unwrap().position
}

fn place(world: &mut World, entity: Entity, at: Vec2) {
    world
        .get_component_mut::<Transform2D>(entity)
        .unwrap()
        .position = at;
}

fn arrange(world: &mut World) {
    let Some(arrangement) = world.remove_resource::<Arrangement>() else {
        return;
    };
    let player = named(world, &["Player"])[0];
    let spot = arrangement.spot.unwrap_or_else(|| position(world, player));
    for enemy in named(world, &["NeonSwarmer", "NeonTank"]) {
        let at = if arrangement.held.contains(&enemy) {
            spot
        } else {
            AWAY
        };
        place(world, enemy, at);
    }
    if arrangement.bolts_away {
        for bolt in tagged(world, "projectile") {
            if !arrangement.own_bolts.contains(&bolt) {
                place(world, bolt, -AWAY);
            }
        }
    }
    world.insert_resource(arrangement);
}

/// The game with a player whose shield is never empty and no input, with the arrangement.
fn start_arranged() -> App {
    let mut app = build();
    set_player(&mut app, STRONG);
    app.startup();
    let mut app = wait_for_loads(app);
    app.insert_resource(Arrangement::default());
    app.add_system(Stage::PreUpdate, arrange);
    app
}

fn arrangement(app: &mut App) -> &mut Arrangement {
    app.world.get_resource_mut::<Arrangement>().unwrap()
}

/// Holds the first `count` swarmers at `spot`, and the other enemies away.
fn hold_swarmers(app: &mut App, count: usize, spot: Option<Vec2>) -> Vec<Entity> {
    let swarmers: Vec<Entity> = named(&app.world, &["NeonSwarmer"])
        .into_iter()
        .take(count)
        .collect();
    assert_eq!(swarmers.len(), count, "too few swarmers");
    let arrangement = arrangement(app);
    arrangement.held = swarmers.clone();
    arrangement.spot = spot;
    swarmers
}

/// Spawns a bolt that stands still at `at`, as the player spawns its bolts.
fn spawn_bolt(app: &mut App, at: Vec2) -> Entity {
    let mut transform = Transform2D::from_xy(at.x, at.y);
    transform.scale = Vec2::new(0.3608, 0.164);
    let collider = Collider2D {
        shape: ColliderShape2D::Circle {
            radius: 0.35 / 0.3608,
        },
        sensor: true,
        layers: vec!["projectile".to_owned()],
        mask: Some(vec!["enemy".to_owned()]),
        ..Collider2D::default()
    };
    let props = json!({ "vx": 0, "vy": 0, "life": 1.0, "damage": 1 });
    let script = ScriptAttachment {
        component: "Projectile".to_owned(),
        props: props.as_object().unwrap().clone(),
    };
    let bolt = app.world.spawn();
    app.world
        .insert_component(bolt, Tag("projectile".to_owned()));
    app.world.insert_component(bolt, transform);
    app.world.insert_component(
        bolt,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );
    app.world.insert_component(bolt, collider);
    app.world
        .insert_component(bolt, ScriptComponents(vec![script]));
    arrangement(app).own_bolts.insert(bolt);
    bolt
}

/// Each explosion sound that was in the mixer.
#[derive(Default)]
struct Explosions(HashSet<SoundId>);

fn count_explosions(world: &mut World) {
    let mixer = world.get_resource::<AudioMixer>().unwrap();
    let server = world.get_resource::<AssetServer>().unwrap();
    let explosions: Vec<SoundId> = mixer
        .sounds()
        .filter(|sound| {
            server
                .path(sound.sound)
                .is_some_and(|path| path.to_string() == EXPLOSION)
        })
        .map(|sound| sound.id)
        .collect();
    world
        .resource_or_default::<Explosions>()
        .0
        .extend(explosions);
}

fn accepted_hits(app: &App) -> Vec<u64> {
    let vibration = app.world.get_resource::<Vibration>().unwrap();
    vibration.log().iter().map(|pulse| pulse.step).collect()
}

fn press_dash(app: &mut App, pressed: bool) {
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_action("dash", pressed);
}

/// Steps one frame at a time until `done`, for at most `seconds`, and gives the frames.
fn step_until(app: &mut App, seconds: f32, mut done: impl FnMut(&App) -> bool) -> u32 {
    for frame in 0..frames(seconds) {
        app.step_frames(1, FRAME);
        if done(app) {
            return frame + 1;
        }
    }
    panic!("nothing happened in {seconds} s");
}

#[test]
fn a_bolt_destroys_an_enemy_on_the_player_and_its_crystal_gives_experience_one_time() {
    let mut app = start_arranged();
    let crystals: HashSet<Entity> = tagged(&app.world, "pickup").into_iter().collect();
    let [swarmer] = hold_swarmers(&mut app, 1, None)[..] else {
        unreachable!()
    };

    // The bolt starts inside the swarmer, and the crystal starts on the player.
    step_until(&mut app, 2.0, |app| !app.world.is_alive(swarmer));
    assert_eq!(shown(&app, "Score"), 10, "the kill gives its score");
    let new: Vec<Entity> = tagged(&app.world, "pickup")
        .into_iter()
        .filter(|crystal| !crystals.contains(crystal))
        .collect();
    assert_eq!(new.len(), 1, "the kill spawns one crystal");

    step_until(&mut app, 0.1, |app| !app.world.is_alive(new[0]));
    assert_eq!(shown(&app, "Score"), 15, "the crystal gives its experience");
    // Hold no enemy, so no kill comes after the pickup.
    arrangement(&mut app).held.clear();
    app.step_frames(frames(0.5), FRAME);
    assert_no_script_error(&app);
    assert_eq!(
        shown(&app, "Score"),
        15,
        "the crystal gives its experience one time"
    );
}

#[test]
fn a_bolt_that_enters_two_enemies_in_one_step_destroys_one() {
    let mut app = start_arranged();
    let swarmers = hold_swarmers(&mut app, 2, Some(Vec2::new(3.0, 0.0)));

    step_until(&mut app, 2.0, |app| {
        swarmers.iter().any(|&swarmer| !app.world.is_alive(swarmer))
    });

    assert_no_script_error(&app);
    let alive = swarmers
        .iter()
        .filter(|&&swarmer| app.world.is_alive(swarmer))
        .count();
    assert_eq!(alive, 1, "one bolt destroyed both enemies");
    assert_eq!(shown(&app, "Score"), 10);
}

#[test]
fn two_bolts_that_enter_one_swarmer_in_one_step_give_one_kill() {
    let mut app = start_arranged();
    app.add_system(Stage::Update, count_explosions);
    let spot = Vec2::new(5.0, 0.0);
    let [swarmer] = hold_swarmers(&mut app, 1, Some(spot))[..] else {
        unreachable!()
    };
    arrangement(&mut app).bolts_away = true;
    app.step_frames(2, FRAME);
    let crystals = tagged(&app.world, "pickup").len();

    spawn_bolt(&mut app, spot);
    spawn_bolt(&mut app, spot);
    step_until(&mut app, 0.5, |app| !app.world.is_alive(swarmer));
    app.step_frames(2, FRAME);

    assert_no_script_error(&app);
    assert_eq!(shown(&app, "Score"), 10, "the score of one kill");
    assert_eq!(
        tagged(&app.world, "pickup").len(),
        crystals + 1,
        "one crystal"
    );
    let explosions = app
        .world
        .get_resource::<Explosions>()
        .map_or(0, |e| e.0.len());
    assert_eq!(explosions, 1, "one explosion sound");
}

#[test]
fn an_enemy_that_stays_on_the_player_hits_again_when_the_immunity_ends() {
    let mut app = start_arranged();
    hold_swarmers(&mut app, 1, None);
    arrangement(&mut app).bolts_away = true;

    app.step_frames(frames(3.5), FRAME);

    assert_no_script_error(&app);
    let hits = accepted_hits(&app);
    assert!(hits.len() >= 3, "too few hits: {hits:?}");
    let immunity = u64::from(frames(IMMUNITY));
    for pair in hits.windows(2) {
        assert_eq!(
            pair[1] - pair[0],
            immunity,
            "the steps of the hits: {hits:?}"
        );
    }
}

#[test]
fn an_enemy_that_stays_on_the_player_hits_in_the_first_step_after_a_dash() {
    let mut app = start_arranged();
    hold_swarmers(&mut app, 1, None);
    arrangement(&mut app).bolts_away = true;
    step_until(&mut app, 2.0, |app| !accepted_hits(app).is_empty());
    // The dash starts before the immunity ends and ends after it.
    app.step_frames(frames(IMMUNITY) - 3, FRAME);
    press_dash(&mut app, true);
    app.step_frames(1, FRAME);
    press_dash(&mut app, false);
    let dash_step = input_step(&app);

    step_until(&mut app, 1.0, |app| accepted_hits(app).len() >= 2);

    assert_no_script_error(&app);
    let hits = accepted_hits(&app);
    // The dash lasts 0.16 s, and its timer counts down in the step of the press too.
    assert_eq!(hits[1] - dash_step, 9, "the steps of the hits: {hits:?}");
}

#[test]
fn an_enemy_that_leaves_the_player_gives_no_more_damage() {
    let mut app = start_arranged();
    hold_swarmers(&mut app, 1, None);
    arrangement(&mut app).bolts_away = true;
    step_until(&mut app, 2.0, |app| !accepted_hits(app).is_empty());

    arrangement(&mut app).held.clear();
    app.step_frames(frames(IMMUNITY * 2.0), FRAME);

    assert_no_script_error(&app);
    assert_eq!(accepted_hits(&app).len(), 1, "a hit after the enemy left");
}

#[test]
fn the_magnet_pulls_a_near_crystal_one_time_in_each_step() {
    let mut app = start_arranged();
    // The second crystal is near the edge of the magnet.
    let distances = [4.0, 4.5];
    let crystals = tagged(&app.world, "pickup");
    assert!(crystals.len() >= distances.len(), "too few crystals");
    for (&crystal, &distance) in crystals.iter().zip(&distances) {
        place(&mut app.world, crystal, Vec2::new(distance, 0.0));
    }
    app.step_frames(1, FRAME);

    assert_no_script_error(&app);
    for (&crystal, &distance) in crystals.iter().zip(&distances) {
        let moved = position(&app.world, crystal).x - distance;
        // The pull is (4.6 - distance) * 3.8 units in a second, toward the player.
        let expected = -(4.6 - distance) * 3.8 * FRAME;
        assert!(
            (moved - expected).abs() < 1e-4,
            "the crystal at {distance} moved {moved}, and one pull is {expected}"
        );
    }
}

/// The fixed step of the input, as the pulse log gives it.
fn input_step(app: &App) -> u64 {
    app.world.get_resource::<InputState>().unwrap().step()
}
