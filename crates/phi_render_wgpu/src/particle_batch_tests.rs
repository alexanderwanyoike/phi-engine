use phi_core::{Entity, Vec3};
use phi_render::ParticleFrame;
use phi_scene::{
    LayerMask, ParticleBlend, ParticleDraw, ParticleDraws, ParticleLook, ParticlePlace, Shape2D,
};

use crate::particle_batch::{ParticleBatch, ParticleBatchDraw, DRAW_STRIDE};

fn draw(entity: u64, emitter: u16, instances: std::ops::Range<u32>) -> ParticleDraw {
    ParticleDraw {
        entity: Entity::from_u64(entity),
        emitter,
        place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
        blend: ParticleBlend::Add,
        look: ParticleLook::Shape(Shape2D::Ring),
        emissive: f32::from(emitter) + 1.0,
        instances,
    }
}

fn frame(draws: Vec<ParticleDraw>) -> ParticleFrame {
    ParticleFrame {
        layer_bits: vec![1; draws.len()],
        draws: ParticleDraws {
            draws,
            instances: Vec::new(),
        },
        soft_effects: false,
    }
}

#[test]
fn each_emitter_is_one_draw_over_its_instances() {
    let frame = frame(vec![draw(1, 0, 0..5), draw(1, 1, 5..6), draw(2, 0, 6..30)]);
    let batch = ParticleBatch::new(&frame, LayerMask::ALL);
    let draws: Vec<_> = batch
        .draws
        .iter()
        .map(|draw| draw.instances.clone())
        .collect();
    assert_eq!(draws, [0..5, 5..6, 6..30]);
    assert_eq!(
        batch.draws[0],
        ParticleBatchDraw {
            blend: ParticleBlend::Add,
            look: ParticleLook::Shape(Shape2D::Ring),
            instances: 0..5,
        }
    );
}

#[test]
fn each_draw_uniform_starts_at_a_webgl2_offset() {
    assert_eq!(
        DRAW_STRIDE as u32,
        wgpu::Limits::downlevel_webgl2_defaults().min_uniform_buffer_offset_alignment
    );
    let frame = frame(vec![draw(1, 0, 0..1), draw(1, 1, 1..2)]);
    let bytes = ParticleBatch::new(&frame, LayerMask::ALL).uniform_bytes();
    assert_eq!(bytes.len(), 2 * DRAW_STRIDE);
    let emissive =
        |slot: usize| f32::from_le_bytes(bytes[slot * DRAW_STRIDE..][..4].try_into().unwrap());
    assert_eq!((emissive(0), emissive(1)), (1.0, 2.0));
}
