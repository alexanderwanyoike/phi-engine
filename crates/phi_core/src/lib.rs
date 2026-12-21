//! Minimal non-plugin ECS kernel, math types, scheduling stages, and plugin trait for Phi Engine.

mod app;
mod entity;
mod hash;
mod math;
mod nearest_name;
mod world;

pub use app::{App, Plugin, Stage};
pub use entity::Entity;
pub use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
pub use hash::{EntityHashMap, TypeIdMap};
pub use math::{
    normalized_rotation, Color, Name, PauseReason, Tag, Time, Transform2D, Transform3D,
};
pub use nearest_name::{known_names_hint, nearest_name};
pub use world::World;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_generations_prevent_stale_access() {
        let mut world = World::new();
        let e1 = world.spawn();
        world.insert_component(e1, Transform2D::from_xy(10.0, 20.0));
        assert!(world.is_alive(e1));
        assert!(world.despawn(e1));
        assert!(!world.is_alive(e1));
        assert!(world.get_component::<Transform2D>(e1).is_none());

        let e2 = world.spawn();
        assert_eq!(e1.index, e2.index);
        assert_ne!(e1.generation, e2.generation);
        assert!(world.is_alive(e2));
        assert!(!world.is_alive(e1));
        assert_eq!(Entity::from_u64(e2.to_u64()), e2);
    }

    #[test]
    fn plugins_and_stages_execute_in_order() {
        struct LogPlugin;
        impl Plugin for LogPlugin {
            fn name(&self) -> &'static str {
                "log_plugin"
            }
            fn build(&self, app: &mut App) {
                app.insert_resource(Vec::<&'static str>::new());
                app.add_system(Stage::Startup, |w| {
                    w.get_resource_mut::<Vec<&'static str>>()
                        .unwrap()
                        .push("startup")
                });
                app.add_system(Stage::PreUpdate, |w| {
                    w.get_resource_mut::<Vec<&'static str>>()
                        .unwrap()
                        .push("pre")
                });
                app.add_system(Stage::Update, |w| {
                    w.get_resource_mut::<Vec<&'static str>>()
                        .unwrap()
                        .push("update")
                });
                app.add_system(Stage::Render, |w| {
                    w.get_resource_mut::<Vec<&'static str>>()
                        .unwrap()
                        .push("render")
                });
            }
        }

        let mut app = App::new();
        app.add_plugin(LogPlugin);
        app.tick(1.0 / 60.0);
        let log = app.world.get_resource::<Vec<&'static str>>().unwrap();
        assert_eq!(log.as_slice(), &["startup", "pre", "update", "render"]);
    }
}
