use phi_core::{App, Entity, Stage, World};
use phi_scene::{Collider3D, PhysicsEvent, PhysicsEventKind, PhysicsEvents};

use crate::Physics3DPlugin;

/// The two entities of the event that another system adds in each fixed step.
struct OtherEvent(Entity, Entity);

fn add_other_event(world: &mut World) {
    let &OtherEvent(first, second) = world.get_resource().unwrap();
    world
        .resource_or_default::<PhysicsEvents>()
        .0
        .push(PhysicsEvent {
            kind: PhysicsEventKind::TriggerEnter,
            first,
            second,
        });
}

fn event_pairs(app: &App) -> Vec<(Entity, Entity)> {
    app.world
        .get_resource::<PhysicsEvents>()
        .unwrap()
        .0
        .iter()
        .map(|event| (event.first, event.second))
        .collect()
}

#[test]
fn a_step_keeps_the_event_of_another_system_and_removes_the_events_of_the_last_step() {
    let mut app = App::new();
    app.add_plugin(Physics3DPlugin);
    let [sensor, wall] = [true, false].map(|sensor| {
        let entity = app.world.spawn();
        app.world.insert_component(
            entity,
            Collider3D {
                sensor,
                ..Collider3D::default()
            },
        );
        entity
    });
    let [one, two] = [app.world.spawn(), app.world.spawn()];
    app.insert_resource(OtherEvent(one, two));
    app.add_system(Stage::FixedUpdate, add_other_event);

    app.tick(1.0 / 60.0);
    assert_eq!(event_pairs(&app), [(one, two), (sensor, wall)]);

    app.tick(1.0 / 60.0);
    assert_eq!(event_pairs(&app), [(one, two)]);
}
