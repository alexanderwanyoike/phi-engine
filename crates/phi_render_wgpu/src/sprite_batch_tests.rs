use phi_core::{Color, Entity, Transform2D, World};
use phi_render::FrameDesc;
use phi_scene::{LayerMask, ParticleBlend, ParticleLook, Shape2D, Sprite2D};

use crate::particle_batch::{ParticleBatch, ParticleBatchDraw};
use crate::sprite_batch::{SpriteBatch, SpriteItem, SpriteKind, SpriteRun};

fn sprite(world: &mut World, z: f32) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::from_xy(0.0, 0.0).with_z(z));
    world.insert_component(entity, Sprite2D::neon(Color::WHITE, 1.0, Shape2D::Quad));
    entity
}

fn particles(entity: Entity, z: f32) -> ParticleBatchDraw {
    ParticleBatchDraw {
        blend: ParticleBlend::Add,
        look: ParticleLook::Shape(Shape2D::Circle),
        instances: 0..1,
        depth: z,
        entity,
        ribbon: false,
        soft_distance: 0.0,
    }
}

fn shapes(instances: std::ops::Range<u32>) -> SpriteItem {
    SpriteItem::Sprites(SpriteRun {
        kind: SpriteKind::Shape,
        instances,
    })
}

/// Particle draws go between the sprites by z, then by entity. A particle draw with the key
/// of a sprite goes after it, so the particles of an entity draw over its sprite.
#[test]
fn particle_draws_go_between_sprites_by_z_then_entity() {
    let mut world = World::new();
    let low = sprite(&mut world, 0.0);
    sprite(&mut world, 1.0);
    let between = world.spawn();
    let second = sprite(&mut world, 1.0);
    let top = sprite(&mut world, 3.0);
    let frame = FrameDesc::extract(&world);
    let particles = ParticleBatch {
        draws: vec![
            particles(top, -1.0),
            particles(between, 1.0),
            particles(second, 1.0),
            particles(low, 5.0),
        ],
        ..ParticleBatch::default()
    };
    let batch = SpriteBatch::new(&frame, LayerMask::ALL, |_, _| true, &particles);
    assert_eq!(
        batch.items,
        [
            SpriteItem::Particles(0),
            shapes(0..2),
            SpriteItem::Particles(1),
            shapes(2..3),
            SpriteItem::Particles(2),
            shapes(3..4),
            SpriteItem::Particles(3),
        ]
    );
}

#[test]
fn a_view_with_only_particles_is_not_empty() {
    let frame = FrameDesc::extract(&World::new());
    let particles = ParticleBatch {
        draws: vec![particles(Entity::from_u64(1), 0.0)],
        ..ParticleBatch::default()
    };
    let batch = SpriteBatch::new(&frame, LayerMask::ALL, |_, _| true, &particles);
    assert!(!batch.is_empty());
}
