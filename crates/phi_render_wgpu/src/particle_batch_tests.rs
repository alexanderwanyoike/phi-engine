use phi_core::{Entity, Vec3};
use phi_render::{Camera3DDesc, ParticleFrame};
use phi_scene::{
    LayerMask, ParticleBlend, ParticleDraw, ParticleDraws, ParticleInstance, ParticleLook,
    ParticlePlace, ParticleQuadKind, Shape2D, ViewLayerNames, ViewLayerSelection,
};

use crate::particle_batch::{ParticleBatch, ParticleBatchDraw, DRAW_STRIDE};

/// A camera at z = 5 that looks along -z, so a view depth is the z of the world point minus 5.
fn camera() -> Camera3DDesc {
    Camera3DDesc {
        position: Vec3::new(0.0, 0.0, 5.0),
        target: Vec3::ZERO,
        up: Vec3::Y,
        fov_y_degrees: 60.0,
        near: 0.1,
        far: 100.0,
        layer_mask: LayerMask::ALL,
    }
}

fn draw(entity: u64, emitter: u16, instances: std::ops::Range<u32>) -> ParticleDraw {
    ParticleDraw {
        entity: Entity::from_u64(entity),
        emitter,
        place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
        blend: ParticleBlend::Add,
        look: ParticleLook::Shape(Shape2D::Ring),
        quad: ParticleQuadKind::Billboard,
        flipbook: None,
        emissive: f32::from(emitter) + 1.0,
        soft_distance: 0.0,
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
        soft_effect_paths: Vec::new(),
    }
}

#[test]
fn each_emitter_is_one_draw_over_its_instances() {
    let frame = frame(vec![draw(1, 0, 0..5), draw(1, 1, 5..6), draw(2, 0, 6..30)]);
    let batch = ParticleBatch::new(&frame, &camera());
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
            depth: -5.0,
            entity: Entity::from_u64(1),
            ribbon: false,
            soft_distance: 0.0,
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
    let bytes = ParticleBatch::new(&frame, &camera()).uniform_bytes();
    assert_eq!(bytes.len(), 2 * DRAW_STRIDE);
    let emissive =
        |slot: usize| f32::from_le_bytes(bytes[slot * DRAW_STRIDE..][..4].try_into().unwrap());
    assert_eq!((emissive(0), emissive(1)), (1.0, 2.0));
}

fn at_z(mut draw: ParticleDraw, z: f32) -> ParticleDraw {
    draw.place = ParticlePlace::ThreeD {
        centre: Vec3::new(1.0, 2.0, z),
    };
    draw
}

#[test]
fn draws_sort_far_to_near_by_the_centre_of_their_emitter() {
    let frame = frame(vec![
        at_z(draw(1, 0, 0..1), 0.0),
        at_z(draw(2, 1, 1..2), -3.0),
        at_z(draw(3, 2, 2..3), 2.0),
        at_z(draw(4, 3, 3..4), -3.0),
    ]);
    let batch = ParticleBatch::new(&frame, &camera());
    let order: Vec<_> = batch
        .draws
        .iter()
        .map(|draw| draw.instances.start)
        .collect();
    assert_eq!(order, [1, 3, 0, 2]);
    let depths: Vec<_> = batch.draws.iter().map(|draw| draw.depth).collect();
    assert_eq!(depths, [-8.0, -8.0, -5.0, -3.0]);
    let bytes = batch.uniform_bytes();
    let emissive: Vec<_> = bytes
        .chunks_exact(DRAW_STRIDE)
        .map(|slot| f32::from_le_bytes(slot[..4].try_into().unwrap()))
        .collect();
    assert_eq!(emissive, [2.0, 4.0, 1.0, 3.0]);
}

#[test]
fn farther_gives_the_next_draws_behind_a_view_depth() {
    let frame = frame(vec![
        at_z(draw(1, 0, 0..1), -3.0),
        at_z(draw(2, 0, 1..2), 0.0),
        at_z(draw(3, 0, 2..3), 2.0),
    ]);
    let batch = ParticleBatch::new(&frame, &camera());
    assert_eq!(batch.farther(0, -9.0), 0..0);
    assert_eq!(batch.farther(0, -5.0), 0..1);
    assert_eq!(batch.farther(1, -6.0), 1..1);
    assert_eq!(batch.farther(1, f32::INFINITY), 1..3);
}

/// The main camera looks along -z and the texture camera along -x. The frame has the alpha
/// particles in the order of the main camera.
#[test]
fn a_texture_view_sorts_a_copy_of_each_alpha_draw_for_its_camera() {
    let mut alpha = draw(1, 0, 0..3);
    alpha.blend = ParticleBlend::Alpha;
    let mut frame = frame(vec![alpha, draw(1, 1, 3..5)]);
    frame.draws.instances = [
        [2.0, -1.0],
        [-3.0, 0.0],
        [0.0, 1.0],
        [-3.0, 0.0],
        [2.0, 0.0],
    ]
    .map(|[x, z]| ParticleInstance {
        position_size: [x, 0.0, z, 0.5],
        ..ParticleInstance::default()
    })
    .to_vec();
    let side = Camera3DDesc {
        position: Vec3::new(5.0, 0.0, 0.0),
        ..camera()
    };
    let mut copies = Vec::new();
    let batch = ParticleBatch::for_texture_view(&frame, &side, &mut copies);
    let ranges: Vec<_> = batch
        .draws
        .iter()
        .map(|draw| draw.instances.clone())
        .collect();
    assert_eq!(ranges, [5..8, 3..5]);
    let xs: Vec<_> = copies.iter().map(|copy| copy.position_size[0]).collect();
    assert_eq!(xs, [-3.0, 0.0, 2.0]);
}

/// A ribbon joins its points in spawn order, so a texture view uses the points of the frame.
#[test]
fn a_texture_view_keeps_the_point_order_of_an_alpha_ribbon() {
    let mut ribbon = draw(1, 0, 0..3);
    ribbon.blend = ParticleBlend::Alpha;
    ribbon.quad = ParticleQuadKind::Ribbon;
    let mut frame = frame(vec![ribbon]);
    frame.draws.instances = [2.0, -3.0, 0.0]
        .map(|x| ParticleInstance {
            position_size: [x, 0.0, 0.0, 0.5],
            ..ParticleInstance::default()
        })
        .to_vec();
    let side = Camera3DDesc {
        position: Vec3::new(5.0, 0.0, 0.0),
        ..camera()
    };
    let mut copies = Vec::new();
    let batch = ParticleBatch::for_texture_view(&frame, &side, &mut copies);
    assert_eq!(batch.draws[0].instances, 0..3);
    assert!(copies.is_empty());
}

fn in_2d(mut draw: ParticleDraw, z: f32) -> ParticleDraw {
    draw.place = ParticlePlace::TwoD { z };
    draw
}

/// 2D draws on the mask sort by z, then by entity. One emitter keeps its spawn order, and
/// the emitters of one entity keep their order.
#[test]
fn a_2d_batch_has_the_2d_draws_on_the_mask_in_the_sprite_order() {
    let names = ViewLayerNames::new(vec!["hud".to_owned()]).unwrap();
    let default = names
        .mask(&ViewLayerSelection::Names(vec!["default".to_owned()]))
        .unwrap();
    let mut frame = frame(vec![
        in_2d(draw(4, 0, 0..2), 1.0),
        in_2d(draw(3, 0, 2..4), 1.0),
        draw(1, 0, 4..6),
        in_2d(draw(5, 0, 6..8), -2.0),
        in_2d(draw(2, 0, 8..10), 0.0),
        in_2d(draw(3, 1, 10..12), 1.0),
    ]);
    frame.layer_bits = vec![names.layer("default").unwrap().bit(); 6];
    frame.layer_bits[4] = names.layer("hud").unwrap().bit();
    let batch = ParticleBatch::new_2d(&frame, default);
    let order: Vec<_> = batch
        .draws
        .iter()
        .map(|draw| (draw.entity.to_u64(), draw.depth, draw.instances.clone()))
        .collect();
    assert_eq!(
        order,
        [
            (5, -2.0, 6..8),
            (3, 1.0, 2..4),
            (3, 1.0, 10..12),
            (4, 1.0, 0..2),
        ]
    );
    let bytes = batch.uniform_bytes();
    let emissive: Vec<_> = bytes
        .chunks_exact(DRAW_STRIDE)
        .map(|slot| f32::from_le_bytes(slot[..4].try_into().unwrap()))
        .collect();
    assert_eq!(emissive, [1.0, 1.0, 2.0, 1.0]);
}
