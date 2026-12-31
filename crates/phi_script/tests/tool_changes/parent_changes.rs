//! Parent changes of a tool. A tick of no time is one script step.

use phi_scene::{despawn_tree, set_parent, ChildOf, Hidden, KeepTransform};

use super::failed_steps::BREAKERS;
use super::*;

/// The cart has the name 8 and the children 1, 2 and 3. The wagon has the name 9 and the child 4.
struct Game {
    app: App,
    reporter: Entity,
    cart: Entity,
    wagon: Entity,
}

/// What the scripts read in the last good step.
#[derive(Debug, PartialEq)]
struct Seen {
    cart: f32,
    wagon: f32,
    parent_of_1: f32,
}

impl Game {
    fn start() -> Self {
        let mut app = start();
        let cart = add_named(&mut app, 8, None);
        let wagon = add_named(&mut app, 9, None);
        for name in 1..=3 {
            add_named(&mut app, name, Some(cart));
        }
        add_named(&mut app, 4, Some(wagon));
        let reporter = add_scripted(&mut app, "TreeReporter");
        let mut game = Self {
            app,
            reporter,
            cart,
            wagon,
        };
        assert_eq!(game.step(), seen(123, 4, 8));
        game
    }

    fn step(&mut self) -> Seen {
        self.app.tick(0.0);
        let read = transform(&mut self.app, self.reporter);
        Seen {
            cart: read.position.x,
            wagon: read.position.y,
            parent_of_1: read.z,
        }
    }

    fn failed_step(&mut self, breaker: Entity) {
        let error = last_error(&self.app).map(str::to_owned);
        transform(&mut self.app, breaker).z = 1.0;
        self.app.tick(0.0);
        assert_ne!(last_error(&self.app), error.as_deref(), "no step failed");
    }

    fn named(&self, name: u32) -> Entity {
        let name = name.to_string();
        let named = self.app.world.query::<Name>().into_iter();
        let mut found = named.filter(|(_, found)| found.0 == name);
        found.next().unwrap().0
    }

    fn put(&mut self, name: u32, parent: Option<Entity>) {
        let child = self.named(name);
        set_parent(&mut self.app.world, child, parent, KeepTransform::Local).unwrap();
    }

    fn parent(&self, name: u32) -> Option<Entity> {
        let link = self.app.world.get_component::<ChildOf>(self.named(name));
        link.map(ChildOf::parent)
    }

    fn sees_1(&mut self) -> bool {
        self.step();
        transform(&mut self.app, self.reporter).rotation == 1.0
    }

    /// A script that puts `child` under `parent` on a signal, and then throws or not.
    fn add_mover(&mut self, child: u32, parent: u32, throws: bool) -> Entity {
        let mover = add_scripted(&mut self.app, "ParentOnSignal");
        self.set_prop(mover, "child", child.to_string().into());
        self.set_prop(mover, "parent", parent.to_string().into());
        self.set_prop(mover, "throws", throws.into());
        mover
    }

    fn set_prop(&mut self, mover: Entity, name: &str, value: serde_json::Value) {
        let scripts = self.app.world.get_component_mut::<ScriptComponents>(mover);
        scripts.unwrap().0[0].props.insert(name.to_owned(), value);
    }
}

fn seen(cart: u16, wagon: u16, parent_of_1: u16) -> Seen {
    Seen {
        cart: cart.into(),
        wagon: wagon.into(),
        parent_of_1: parent_of_1.into(),
    }
}

fn add_named(app: &mut App, name: u32, parent: Option<Entity>) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Name(name.to_string()));
    app.world.insert_component(entity, Transform2D::default());
    set_parent(&mut app.world, entity, parent, KeepTransform::Local).unwrap();
    entity
}

#[test]
fn both_parents_get_the_child_order_of_rust() {
    let mut game = Game::start();
    game.put(2, Some(game.wagon));
    game.put(1, Some(game.wagon));
    assert_eq!(game.step(), seen(3, 421, 9));

    game.put(1, None);
    assert_eq!(game.step(), seen(3, 42, 0));
}

#[test]
fn a_child_that_goes_to_the_end_of_its_own_parent_changes_the_order() {
    let mut game = Game::start();
    game.put(1, Some(game.wagon));
    game.put(1, Some(game.cart));
    assert_eq!(game.step(), seen(231, 4, 8));
}

#[test]
fn a_change_with_new_and_removed_siblings_keeps_the_child_order() {
    let mut game = Game::start();
    let removed = game.named(1);
    despawn_tree(&mut game.app.world, removed);
    add_named(&mut game.app, 5, Some(game.cart));
    game.put(4, Some(game.cart));
    game.put(2, Some(game.cart));
    add_named(&mut game.app, 6, Some(game.cart));
    assert_eq!(game.step(), seen(35426, 0, 0));
}

#[test]
fn many_changes_in_one_step_keep_the_child_order_of_both_parents() {
    let mut game = Game::start();
    for name in 5..=6 {
        add_named(&mut game.app, name, None);
    }
    game.step();

    for name in [4, 5, 3] {
        game.put(name, Some(game.cart));
    }
    for name in [6, 2] {
        game.put(name, Some(game.wagon));
    }
    assert_eq!(game.step(), seen(1453, 62, 8));
}

#[test]
fn a_new_entity_can_be_the_new_parent() {
    let mut game = Game::start();
    let new = add_named(&mut game.app, 7, Some(game.wagon));
    game.put(1, Some(new));
    assert_eq!(game.step(), seen(23, 47, 7));
}

#[test]
fn a_child_that_leaves_a_removed_parent_gets_its_new_parent() {
    let mut game = Game::start();
    game.put(1, Some(game.wagon));
    despawn_tree(&mut game.app.world, game.cart);
    assert_eq!(game.step(), seen(0, 41, 9));
}

#[test]
fn an_old_link_to_a_removed_parent_does_not_stop_a_new_link() {
    let mut game = Game::start();
    let lamp = game.named(1);
    game.put(1, None);
    game.put(8, Some(lamp));
    game.put(9, Some(game.cart));
    assert_eq!(game.step(), seen(239, 4, 0));

    game.put(9, None);
    despawn_tree(&mut game.app.world, game.cart);
    game.put(1, Some(game.wagon));
    assert_eq!(game.step(), seen(0, 41, 9));
}

#[test]
fn a_child_of_a_hidden_parent_is_not_visible_in_its_tree() {
    let mut game = Game::start();
    game.app.world.insert_component(game.wagon, Hidden);
    assert!(game.sees_1());

    game.put(1, Some(game.wagon));
    assert!(!game.sees_1());

    game.put(1, None);
    assert!(game.sees_1());
}

#[test]
fn a_script_parent_change_in_the_same_step_stays() {
    let mut game = Game::start();
    let other = add_named(&mut game.app, 7, None);
    let mover = game.add_mover(1, 7, false);
    game.step();

    game.put(1, Some(game.wagon));
    transform(&mut game.app, mover).z = 1.0;
    game.step();

    assert_eq!(game.step(), seen(23, 4, 7));
    assert_eq!(game.parent(1), Some(other));
}

#[test]
fn a_spawn_after_a_script_parent_change_keeps_the_child_order_of_rust() {
    let mut game = Game::start();
    let mover = game.add_mover(1, 9, false);
    game.set_prop(mover, "spawned", "5".into());
    game.step();
    transform(&mut game.app, mover).z = 1.0;
    game.step();

    game.put(2, Some(game.wagon));
    assert_eq!(game.step(), seen(3, 4512, 9));
}

#[test]
fn a_tool_change_after_a_script_parent_change_stays() {
    let mut game = Game::start();
    let mover = game.add_mover(1, 9, false);
    game.step();
    transform(&mut game.app, mover).z = 1.0;
    game.step();

    game.put(1, Some(game.cart));
    assert_eq!(game.step(), seen(231, 4, 8));
}

#[test]
fn a_change_that_goes_back_after_a_failed_step_reaches_the_scripts() {
    for name in BREAKERS {
        let mut game = Game::start();
        let breaker = add_scripted(&mut game.app, name);
        game.app
            .world
            .insert_component(breaker, Sprite2D::default());
        game.step();

        game.put(1, Some(game.wagon));
        game.failed_step(breaker);
        game.put(1, Some(game.cart));
        assert_eq!(game.step(), seen(231, 4, 8), "{name}");
    }
}

#[test]
fn a_script_parent_change_from_a_failed_step_stays_after_a_tool_change() {
    let mut game = Game::start();
    add_named(&mut game.app, 7, None);
    let mover = game.add_mover(1, 7, true);
    game.step();
    game.failed_step(mover);

    game.put(1, Some(game.wagon));
    assert_eq!(game.step(), seen(23, 4, 7));
    assert_eq!(game.step(), seen(23, 4, 7));
}

#[test]
fn a_script_parent_change_that_would_make_a_cycle_does_not_stop_a_tool_change() {
    let mut game = Game::start();
    let mover = game.add_mover(1, 9, true);
    game.step();
    game.failed_step(mover);

    let lamp = game.named(1);
    game.put(9, Some(lamp));
    game.step();
    // Rust refuses the change of the script, so the scripts get the parent in Rust again.
    assert_eq!(game.step(), seen(123, 4, 8));
    assert_eq!(game.parent(9), Some(lamp));
}

#[test]
fn a_script_change_that_only_rust_accepts_after_a_failed_step_reaches_the_scripts() {
    let mut game = Game::start();
    let first = game.add_mover(8, 9, false);
    let second = game.add_mover(1, 2, true);
    game.step();
    transform(&mut game.app, first).z = 1.0;
    game.failed_step(second);

    game.put(9, Some(game.named(1)));
    game.step();
    assert_eq!(game.parent(8), None);
    assert_eq!(game.step(), seen(23, 4, 2));
}

#[test]
fn a_tool_change_next_to_a_script_change_from_a_failed_step_keeps_the_child_order() {
    let mut game = Game::start();
    let mover = game.add_mover(1, 9, true);
    game.step();
    game.failed_step(mover);

    game.put(4, Some(game.cart));
    game.put(2, Some(game.wagon));
    game.put(3, Some(game.cart));
    game.step();
    assert_eq!(game.step(), seen(43, 21, 9));
}

#[test]
fn a_script_parent_that_a_tool_removes_does_not_stop_another_script_change() {
    let mut game = Game::start();
    game.put(1, None);
    game.put(2, None);
    game.put(9, Some(game.cart));
    let first = game.add_mover(2, 9, false);
    let second = game.add_mover(1, 2, true);
    game.step();
    transform(&mut game.app, first).z = 1.0;
    game.failed_step(second);

    let lamp = game.named(1);
    game.put(8, Some(lamp));
    despawn_tree(&mut game.app.world, game.wagon);
    assert_eq!(game.step(), seen(3, 0, 2));
    assert_eq!(game.step(), seen(3, 0, 2));
}

#[test]
fn a_new_parent_from_a_failed_step_can_go_below_its_child() {
    let mut game = Game::start();
    let breaker = add_scripted(&mut game.app, "ThrowOnSignal");
    game.step();

    let new = add_named(&mut game.app, 7, None);
    game.put(9, Some(new));
    game.failed_step(breaker);
    game.put(9, None);
    set_parent(
        &mut game.app.world,
        new,
        Some(game.wagon),
        KeepTransform::Local,
    )
    .unwrap();
    assert_eq!(game.step(), seen(123, 47, 8));
}
