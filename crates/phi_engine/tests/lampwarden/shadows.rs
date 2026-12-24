//! Which meshes cast a shadow from which light.

use phi_core::Name;
use phi_scene::{descendants, NotShadowCaster};

use crate::game::{Game, LAMPS};

/// The tray and the post are just below the shadowed light of the lamp, so as casters they
/// would put a wide dark disc on the ground under a lit lamp.
#[test]
fn the_tray_and_the_post_of_each_lamp_cast_no_shadow() {
    for (scene, game, lamps) in scenes() {
        for lamp in lamps {
            let stand = format!("LampStand{}", lamp.trim_start_matches("Lamp"));
            for part in ["LampTray", "LampPost"] {
                assert!(
                    !casts_shadow(&game, &stand, part),
                    "{part} of {stand} casts a shadow in {scene}"
                );
            }
        }
    }
}

/// The light of the hearth is 0.5 m above its rim, so as casters the base, the rim and the
/// coals would put a dark band on the ground around the hearth.
#[test]
fn the_base_the_rim_and_the_coals_of_the_hearth_cast_no_shadow() {
    for (scene, game, _) in scenes() {
        for part in ["HearthBase", "HearthRim", "Coals"] {
            assert!(
                !casts_shadow(&game, "Fireplace", part),
                "{part} casts a shadow in {scene}"
            );
        }
    }
}

/// The logs and the flame are just below or around the light of the hearth, so as casters they
/// would put dark spokes on the paving.
#[test]
fn the_logs_and_the_flame_of_the_hearth_cast_no_shadow() {
    for (scene, game, _) in scenes() {
        for part in ["Log1", "Log2", "Log3", "FlameCore"] {
            assert!(
                !casts_shadow(&game, "Fireplace", part),
                "{part} casts a shadow in {scene}"
            );
        }
    }
}

/// The game scene and the title scene, with the lamps that each one shows. The title shows the
/// hearth and the lamp at the house in the same light as the game.
fn scenes() -> [(&'static str, Game, &'static [&'static str]); 2] {
    [
        ("main.scn", Game::start_without_glooms(), &LAMPS),
        ("title.scn", Game::from_title(), &["Lamp3"]),
    ]
}

/// Whether the part of a prefab instance casts a shadow. The parts of each instance have the
/// same names, so the instance root tells them apart.
fn casts_shadow(game: &Game, instance: &str, part: &str) -> bool {
    let world = &game.app.world;
    let entity = descendants(world, game.entity(instance))
        .into_iter()
        .find(|&child| {
            world
                .get_component::<Name>(child)
                .is_some_and(|name| name.0 == part)
        })
        .unwrap_or_else(|| panic!("{instance} has no part named {part}"));
    world.get_component::<NotShadowCaster>(entity).is_none()
}
