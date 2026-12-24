//! Which meshes cast a shadow from which light.

use phi_core::{Entity, Name, Tag, World};
use phi_scene::{
    descendants, DirectionalLight, LayerMask, Mesh3D, NotShadowCaster, PointLight, ViewLayer,
};

use crate::game::{Game, LAMPS};

/// The meshes that hold a light. A light inside its own mesh would be dark, so no light casts
/// their shadows.
const EMITTERS: [&str; 3] = ["Lantern", "Hearth", "FlameCore"];

/// The fittings just below the light of a lamp. As casters of that light, the tray and the post
/// would put a wide dark disc on the ground under the lamp.
const LAMP_FITTINGS: [&str; 2] = ["LampPost", "LampTray"];

/// The light of the hearth is 0.5 m above its rim. As casters of that light, the base, the rim
/// and the coals would put a dark band on the ground around the hearth, and the logs would put
/// dark spokes on the paving.
const HEARTH_FITTINGS: [&str; 6] = ["HearthBase", "HearthRim", "Coals", "Log1", "Log2", "Log3"];

/// The game scene with its Glooms and the title scene, with the lamps that each one shows.
fn scenes() -> [(&'static str, Game, &'static [&'static str]); 2] {
    let mut game = Game::start();
    game.run(0.1);
    [
        ("main.scn", game, &LAMPS),
        ("title.scn", Game::from_title(), &["Lamp3"]),
    ]
}

fn name(world: &World, entity: Entity) -> &str {
    world
        .get_component::<Name>(entity)
        .map_or("", |name| name.0.as_str())
}

/// The names of the meshes that do not cast a shadow from a light with this mask, sorted.
fn not_cast(world: &World, mask: LayerMask) -> Vec<String> {
    let mut names: Vec<String> = world
        .query::<Mesh3D>()
        .into_iter()
        .map(|(entity, _)| entity)
        .filter(|&entity| {
            let layer = world
                .get_component::<ViewLayer>(entity)
                .copied()
                .unwrap_or_default();
            world.get_component::<NotShadowCaster>(entity).is_some() || !mask.includes(layer.bit())
        })
        .map(|entity| name(world, entity).to_owned())
        .collect();
    names.sort();
    names
}

/// The names that a light leaves out: the emitters of the scene and the given fittings, each
/// as many times as the scene has it.
fn expected(world: &World, fittings: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = world
        .query::<Mesh3D>()
        .into_iter()
        .map(|(entity, _)| name(world, entity).to_owned())
        .filter(|name| {
            EMITTERS.contains(&name.as_str())
                || name.starts_with("Lamp") && name[4..].parse::<u8>().is_ok()
                || fittings.contains(&name.as_str())
        })
        .collect();
    names.sort();
    names
}

fn light_mask(game: &Game, light: &str) -> LayerMask {
    game.app
        .world
        .get_component::<PointLight>(game.entity(light))
        .unwrap()
        .shadow_caster_layers
}

/// The owner saw a wrong shadow at a lit lamp. Each lamp and the hearth leave out only the
/// fittings next to their light, so the warden, the Glooms and the obstacles still cast.
#[test]
fn each_lamp_and_the_hearth_leave_out_only_their_own_fittings() {
    for (scene, game, lamps) in scenes() {
        let world = &game.app.world;
        for lamp in lamps.iter().copied() {
            assert_eq!(
                not_cast(world, light_mask(&game, lamp)),
                expected(world, &LAMP_FITTINGS),
                "{lamp} in {scene}"
            );
        }
        assert_eq!(
            not_cast(world, light_mask(&game, "Hearth")),
            expected(world, &HEARTH_FITTINGS),
            "Hearth in {scene}"
        );
    }
}

/// The lantern of the warden and the moon cast the shadows of the fittings too.
#[test]
fn the_lantern_and_the_moon_leave_out_only_the_emitters() {
    for (scene, game, _) in scenes() {
        let world = &game.app.world;
        let moon = world.get_resource::<DirectionalLight>().unwrap();
        for (light, mask) in [
            ("moon", moon.shadow_caster_layers),
            ("Lantern", light_mask(&game, "Lantern")),
        ] {
            assert_eq!(
                not_cast(world, mask),
                expected(world, &[]),
                "{light} in {scene}"
            );
        }
    }
}

/// The warden and the Glooms are on the default layer and are not emitters, so each lamp and the
/// hearth cast their shadows.
#[test]
fn the_warden_and_the_glooms_cast_a_shadow_from_each_lamp() {
    let (_, game, _) = scenes().into_iter().next().unwrap();
    let world = &game.app.world;
    let mut bodies: Vec<Entity> = world
        .query::<Tag>()
        .into_iter()
        .filter(|(_, tag)| tag.0 == "gloom")
        .map(|(entity, _)| entity)
        .collect();
    assert_eq!(bodies.len(), 3, "the Glooms did not come");
    bodies.push(game.entity("Warden"));
    let meshes: Vec<Entity> = bodies
        .into_iter()
        .flat_map(|body| std::iter::once(body).chain(descendants(world, body)))
        .filter(|&entity| world.get_component::<Mesh3D>(entity).is_some())
        .filter(|&entity| !EMITTERS.contains(&name(world, entity)))
        .collect();
    assert!(meshes.len() > 3);
    for light in LAMPS.iter().copied().chain(["Hearth"]) {
        let mask = light_mask(&game, light);
        for &mesh in &meshes {
            let layer = world
                .get_component::<ViewLayer>(mesh)
                .copied()
                .unwrap_or_default();
            assert!(
                world.get_component::<NotShadowCaster>(mesh).is_none()
                    && mask.includes(layer.bit()),
                "{} casts no shadow from {light}",
                name(world, mesh)
            );
        }
    }
}
