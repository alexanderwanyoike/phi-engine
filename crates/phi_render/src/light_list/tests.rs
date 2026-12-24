use std::cell::Cell;

use super::*;
use crate::{SpotCone, SpotLightDesc};
use phi_core::{Color, Mat4, World};
use phi_scene::{LayerMask, Material3D, MeshShape3D, MeshSource3D};

thread_local! {
    pub(super) static SPOT_PREPARATIONS: Cell<usize> = const { Cell::new(0) };
}

#[test]
fn many_meshes_share_the_spot_cones_and_keep_the_first_sixteen_reaching_indices() {
    let mut frame = FrameDesc::extract(&World::new());
    let mesh = MeshInstanceDesc {
        entity: None,
        layer_bit: 1,
        mesh: MeshSource3D::Shape(MeshShape3D::Cube),
        transform: Mat4::IDENTITY,
        material: Material3D::default(),
        not_shadow_caster: false,
        not_shadow_receiver: false,
        skin: None,
    };
    frame.meshes = vec![mesh; 32];
    frame.spot_lights = (0..64)
        .map(|index| SpotLightDesc {
            position: Vec3::Z * 4.0,
            direction: if index % 2 == 0 {
                Vec3::Z
            } else {
                -Vec3::Z * 2.0
            },
            color: Color::WHITE,
            intensity: 1.0,
            range: 10.0,
            cone: SpotCone::new(0.2, 0.5),
            shadows: false,
            shadow_depth_bias: 0.0,
            shadow_normal_bias: 0.0,
            shadow_caster_mask: LayerMask::ALL,
        })
        .collect();
    SPOT_PREPARATIONS.set(0);
    let lists = LightList::for_frame(&frame);
    assert_eq!(lists.len(), 32);
    for list in lists {
        assert_eq!(
            list.indices(),
            &[1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31]
        );
    }
    assert_eq!(SPOT_PREPARATIONS.get(), 64);
}
