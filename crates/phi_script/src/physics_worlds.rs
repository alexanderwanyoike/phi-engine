use phi_core::World;
use phi_physics::PhysicsWorld3D;

/// A script phase takes the physics out of the world for its queries, so each way out of the
/// phase puts it back.
pub(crate) struct PhysicsWorlds {
    pub(crate) three: Option<PhysicsWorld3D>,
}

impl PhysicsWorlds {
    pub(crate) fn take(world: &mut World) -> Self {
        let mut three = world.remove_resource::<PhysicsWorld3D>();
        if let Some(physics) = &mut three {
            physics.prepare_queries(world);
        }
        Self { three }
    }

    pub(crate) fn put_back(self, world: &mut World) {
        if let Some(physics) = self.three {
            world.insert_resource(physics);
        }
    }
}
