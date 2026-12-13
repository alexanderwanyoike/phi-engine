use phi_core::Vec3;
use rapier3d::prelude::{
    ColliderBuilder, PhysicsWorld, RigidBodyBuilder, RigidBodyHandle, SoftBodyBuilder,
    SoftBodyHandle, SoftBodyMaterial, SpringCoefficients, Vector,
};

const WIDTH: usize = 3;
pub(super) const PIN: usize = 3 * WIDTH;
const MAX_STEP: f32 = 1.0 / 120.0;

fn vector(p: Vec3) -> Vector {
    Vector::from_array(p.to_array())
}

pub(super) struct Contact {
    pub center: Vec3,
    pub radius: f32,
}

pub(super) struct Panel {
    world: PhysicsWorld,
    cloth: SoftBodyHandle,
    proxies: Vec<RigidBodyHandle>,
    pub pos: Vec<Vec3>,
}

impl Panel {
    pub fn new(points: &[Vec3], contacts: &[Contact]) -> Self {
        let mut world = PhysicsWorld::new();
        // Keep Rapier's stretch, shear and bend topology but use the authored rest shape.
        let cloth = SoftBodyBuilder::cloth(
            vector(points[0]),
            vector(points[WIDTH] - points[0]),
            vector(points[1] - points[0]),
            points.len() / WIDTH,
            WIDTH,
        )
        .positions(points.iter().copied().map(vector).collect())
        .pinned_particles(0..PIN as u32)
        .material(SoftBodyMaterial {
            edge_softness: SpringCoefficients::new(650.0, 1.0),
            bend_softness: SpringCoefficients::new(65.0, 1.0),
            ..Default::default()
        })
        .additional_solver_iterations(2)
        .linear_damping(4.0)
        .self_contacts(false);
        let cloth = world.insert_soft_body(cloth);
        let proxies = contacts
            .iter()
            .map(|contact| {
                world
                    .insert(
                        RigidBodyBuilder::kinematic_position_based()
                            .translation(vector(contact.center)),
                        ColliderBuilder::ball(contact.radius).friction(0.15),
                    )
                    .0
            })
            .collect();
        Self {
            world,
            cloth,
            proxies,
            pos: points.to_vec(),
        }
    }

    pub fn step(&mut self, points: &[Vec3], dt: f32, contacts: &[Contact]) {
        if self.pos.len() != points.len()
            || self.proxies.len() != contacts.len()
            || self.pos[0].distance(points[0]) > 1.5
            || dt > 0.12
        {
            *self = Self::new(points, contacts);
            return;
        }
        let steps = (dt / MAX_STEP).ceil() as usize;
        for remaining in (1..=steps).rev() {
            self.world.integration_parameters.dt = dt / steps as f32;
            let t = 1.0 / remaining as f32;
            let cloth = &mut self.world.soft_bodies[self.cloth];
            for (i, &target) in points[..PIN].iter().enumerate() {
                let next = cloth.particle_position(i).lerp(vector(target), t);
                cloth.set_particle_kinematic_target(i, next);
            }
            for (&handle, contact) in self.proxies.iter().zip(contacts) {
                let proxy = &mut self.world.bodies[handle];
                let next = proxy.translation().lerp(vector(contact.center), t);
                proxy.set_next_kinematic_translation(next);
            }
            self.world.step();
        }
        self.pos[..PIN].copy_from_slice(&points[..PIN]);
        let cloth = &self.world.soft_bodies[self.cloth];
        for (i, p) in self.pos.iter_mut().enumerate().skip(PIN) {
            *p = Vec3::from_array(cloth.particle_position(i).to_array());
        }
    }
}
