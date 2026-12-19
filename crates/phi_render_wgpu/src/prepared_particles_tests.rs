use phi_core::{Entity, Vec3, World};
use phi_render::{Camera3DDesc, FrameDesc, TextureView3D, ViewCamera, ViewDesc};
use phi_scene::{
    CameraClear, ParticleBlend, ParticleDraw, ParticleDraws, ParticleInstance, ParticleLook,
    ParticlePlace, ParticleQuadKind, RenderTextureSize, RenderTextures, Shape2D, ViewLayerNames,
    ViewLayerSelection,
};

use crate::particle_batch::DRAW_STRIDE;
use crate::prepared_particles::PreparedParticles;
use crate::soft_edges::SoftEdges;

fn view(entity: u64, camera: Camera3DDesc, target: phi_scene::RenderTextureId) -> ViewDesc {
    ViewDesc {
        entity: Entity::from_u64(entity),
        target,
        order: 0,
        camera: ViewCamera::ThreeD(TextureView3D {
            camera,
            clear: CameraClear::Sky,
            clip_plane: None,
        }),
    }
}

/// An alpha draw on the portal layer and an add draw on the default layer. The main view and
/// view A draw both layers, and view B draws only the portal layer.
#[test]
fn each_texture_view_has_its_own_slots_and_alpha_copies() {
    let names = ViewLayerNames::new(vec!["portal".to_owned()]).unwrap();
    let portal = names.layer("portal").unwrap().bit();
    let default = names.layer("default").unwrap().bit();
    let only_portal = names
        .mask(&ViewLayerSelection::Names(vec!["portal".to_owned()]))
        .unwrap();
    let draw = |blend, emissive, instances| ParticleDraw {
        entity: Entity::from_u64(1),
        emitter: 0,
        place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
        blend,
        look: ParticleLook::Shape(Shape2D::Circle),
        quad: ParticleQuadKind::Billboard,
        flipbook: None,
        emissive,
        soft_distance: 0.0,
        instances,
    };
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = Vec3::new(0.0, 0.0, 5.0);
    frame.particles.draws = ParticleDraws {
        draws: vec![
            draw(ParticleBlend::Alpha, 1.0, 0..2),
            draw(ParticleBlend::Add, 2.0, 2..3),
        ],
        instances: vec![ParticleInstance::default(); 3],
    };
    frame.particles.layer_bits = vec![portal, default];
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(8, 8))].into()).unwrap();
    let target = textures.get("view").unwrap().0;
    let side = Camera3DDesc {
        position: Vec3::new(5.0, 0.0, 0.0),
        ..frame.camera_3d
    };
    frame.views = vec![
        view(10, side, target),
        view(
            11,
            Camera3DDesc {
                layer_mask: only_portal,
                ..side
            },
            target,
        ),
    ];

    let prepared = PreparedParticles::new(&frame, SoftEdges::Off);
    let (a, b) = (
        &prepared.textures[&Entity::from_u64(10)],
        &prepared.textures[&Entity::from_u64(11)],
    );
    assert_eq!(
        (prepared.main.first_slot, a.first_slot, b.first_slot),
        (0, 2, 4)
    );
    assert_eq!(a.draws[0].instances, 3..5);
    assert_eq!(b.draws[0].instances, 5..7);
    assert_eq!(b.draws.len(), 1);
    assert_eq!(prepared.copies.len(), 4);

    let bytes = prepared.uniform_bytes();
    let emissive: Vec<f32> = bytes
        .chunks_exact(DRAW_STRIDE)
        .map(|slot| f32::from_le_bytes(slot[..4].try_into().unwrap()))
        .collect();
    assert_eq!(emissive, [1.0, 2.0, 1.0, 2.0, 1.0]);
}

/// One entity with a 3D and a 2D texture camera has two views. Each view keeps its own batch
/// and its own slots.
#[test]
fn an_entity_with_a_3d_and_a_2d_texture_camera_keeps_both_batches() {
    let draw = |place, emissive, instances| ParticleDraw {
        entity: Entity::from_u64(1),
        emitter: 0,
        place,
        blend: ParticleBlend::Add,
        look: ParticleLook::Shape(Shape2D::Circle),
        quad: ParticleQuadKind::Billboard,
        flipbook: None,
        emissive,
        soft_distance: 0.0,
        instances,
    };
    let mut frame = FrameDesc::extract(&World::new());
    frame.particles.draws = ParticleDraws {
        draws: vec![
            draw(ParticlePlace::ThreeD { centre: Vec3::ZERO }, 3.0, 0..2),
            draw(ParticlePlace::TwoD { z: 0.0 }, 2.0, 2..3),
        ],
        instances: vec![ParticleInstance::default(); 3],
    };
    frame.particles.layer_bits = vec![1, 1];
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(8, 8))].into()).unwrap();
    let target = textures.get("view").unwrap().0;
    let both = 10;
    frame.views = vec![
        view(both, frame.camera_3d, target),
        ViewDesc {
            camera: ViewCamera::TwoD(frame.camera_2d),
            ..view(both, frame.camera_3d, target)
        },
    ];

    let prepared = PreparedParticles::new(&frame, SoftEdges::Off);
    let view_3d = &prepared.textures[&Entity::from_u64(both)];
    assert_eq!(view_3d.draws.len(), 1);
    assert_eq!(view_3d.draws[0].instances, 0..2);

    let bytes = prepared.uniform_bytes();
    let emissive: Vec<f32> = bytes
        .chunks_exact(DRAW_STRIDE)
        .map(|slot| f32::from_le_bytes(slot[..4].try_into().unwrap()))
        .collect();
    assert_eq!(emissive, [3.0, 2.0, 3.0, 2.0]);
}

/// The `soft` field of each uniform slot: `soft_distance`, near and far.
fn soft_fields(prepared: &PreparedParticles) -> Vec<[f32; 3]> {
    prepared
        .uniform_bytes()
        .chunks_exact(DRAW_STRIDE)
        .map(|slot| {
            std::array::from_fn(|i| {
                f32::from_le_bytes(slot[64 + i * 4..68 + i * 4].try_into().unwrap())
            })
        })
        .collect()
}

/// Only the main view has the depth of its opaque scene, so a texture view of a soft draw has
/// hard edges.
#[test]
fn soft_edges_are_on_the_main_view_only() {
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = Vec3::new(0.0, 0.0, 5.0);
    frame.particles.draws = ParticleDraws {
        draws: vec![ParticleDraw {
            entity: Entity::from_u64(1),
            emitter: 0,
            place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
            blend: ParticleBlend::Alpha,
            look: ParticleLook::Shape(Shape2D::Circle),
            quad: ParticleQuadKind::Billboard,
            flipbook: None,
            emissive: 1.0,
            soft_distance: 1.5,
            instances: 0..1,
        }],
        instances: vec![ParticleInstance::default()],
    };
    frame.particles.layer_bits = vec![1];
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(8, 8))].into()).unwrap();
    frame.views = vec![view(10, frame.camera_3d, textures.get("view").unwrap().0)];
    let (near, far) = (frame.camera_3d.near, frame.camera_3d.far);

    assert_eq!(
        soft_fields(&PreparedParticles::new(&frame, SoftEdges::InScenePass)),
        [[1.5, near, far], [0.0; 3]]
    );
    assert_eq!(
        soft_fields(&PreparedParticles::new(&frame, SoftEdges::Off)),
        [[0.0; 3], [0.0; 3]]
    );
}
