//! Tests that fixed cases give the stated `f32` bits on the desktop, as
//! `crates/phi_scene/tests/world_transform_bits.rs` does for transforms. The expected values
//! come from the C arithmetic of Godot `rand_from_seed` and `idhash`, done again by hand. The
//! shape and force case comes from the same steps done again in numpy `float32`, with `sinf`,
//! `cosf`, `expf` and `cbrtf` as the rounded value of the `f64` function. The curves and
//! prewarm case comes from the same numpy steps.

mod common;

use common::{ParticleApp, STEP};
use phi_core::Vec3;
use phi_particles::ParticleRng;
use phi_scene::ParticleDraws;
use serde_json::json;

#[test]
fn idhash_gives_the_stated_bits() {
    assert_eq!(ParticleRng::hash(7), 0x08d5_d6f3);
    assert_eq!(ParticleRng::hash(0x08d5_d6f3), 0xf724_c885);
}

#[test]
fn rand_from_seed_gives_the_stated_bits() {
    for (seed, expected) in [
        (7, [0x3f4b_91cc, 0x3f1c_979d, 0x3f39_f4ba, 0x3eaa_52aa]),
        (0xffff_ffff, [0x3f3e_58be, 0x3f45_0ec5, 0, 0]),
    ] {
        let mut rng = ParticleRng::new(seed);
        for bits in expected.into_iter().take_while(|bits| *bits != 0) {
            assert_eq!(rng.next_f32().to_bits(), bits, "seed {seed:#x}");
        }
    }
}

#[test]
fn an_emitter_gives_the_stated_seeds_lifetimes_and_ages() {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": [0.5, 1.5], "rate": 64,
    }));
    app.step(16, STEP);
    let store = app.emitter(0).store();
    assert_eq!(
        store.seeds(),
        [
            0xf724_c885,
            0x5bc6_5784,
            0xf018_7798,
            0x8c82_6131,
            0x11fe_e041,
            0xa909_3883,
            0xb4ff_a042,
            0x3ea6_0c35,
            0xacf2_adfe,
            0xbbe1_3162,
            0x0e4c_883b,
            0xc9e5_ca21,
            0x8725_6fe7,
            0x5997_2cea,
            0x01fd_3a08,
            0x099b_da40,
        ]
    );
    let lifetimes: Vec<u32> = store.lifetimes().iter().map(|v| v.to_bits()).collect();
    assert_eq!(
        lifetimes,
        [
            0x3f87_9c48,
            0x3fa5_1765,
            0x3f89_ffca,
            0x3f8e_5d4e,
            0x3faa_50ea,
            0x3fb9_ed7a,
            0x3f26_9526,
            0x3f85_dac6,
            0x3faa_0c6a,
            0x3fba_fefb,
            0x3fb0_6970,
            0x3f20_c721,
            0x3f68_b468,
            0x3fb2_4cf2,
            0x3fb2_1ef2,
            0x3f92_56d2,
        ]
    );
    let ages: Vec<f32> = (0..16).rev().map(|step| step as f32 * STEP).collect();
    assert_eq!(store.ages(), ages);
}

/// The bits of each part of each vector.
fn vector_bits(vectors: &[Vec3]) -> Vec<[u32; 3]> {
    vectors
        .iter()
        .map(|vector| vector.to_array().map(f32::to_bits))
        .collect()
}

#[test]
fn a_sphere_with_spread_and_forces_gives_the_stated_bits() {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": 10, "rate": 64,
        "emission_shape": { "kind": "sphere", "radius": 2 },
        "direction": [0, 1, 1], "spread_degrees": 30, "speed": [1, 3],
        "gravity": [0, -9.8, 0], "drag": 0.5,
        "radial_acceleration": 1.5, "tangential_acceleration": 2,
    }));
    app.step(4, STEP);
    let store = app.emitter(0).store();
    assert_eq!(
        vector_bits(store.positions()),
        [
            [0x3e98_6003, 0x3f9b_6f7f, 0x3f04_2761],
            [0xbeee_a98f, 0x3f85_6295, 0x3f00_1b3f],
            [0x3fae_4549, 0x3e83_cabb, 0xbd94_6846],
            [0xbfa5_d8f6, 0x3fb8_2399, 0x3ece_44d8],
        ]
    );
    assert_eq!(
        vector_bits(store.velocities()),
        [
            [0xbddb_dcbc, 0x3f3c_d361, 0x3f91_30c3],
            [0x3f16_5c01, 0x3eff_0a54, 0x3fa8_c6f2],
            [0xbeb7_9d6b, 0x3f9a_5402, 0x3ff1_1a49],
            [0x3f32_ddfc, 0x3f81_42e8, 0x3f77_ace6],
        ]
    );
}

#[test]
fn curves_and_prewarm_give_the_stated_bits() {
    let mut app = ParticleApp::new(json!({
        "name": "sparks", "lifetime": [1, 2], "rate": 30, "prewarm": 0.25,
        "direction": [1, 0, 0], "speed": 1, "gravity": [0, -2, 0], "drag": 0.5,
        "size": { "start": [0.1, 0.3], "curve": [[0, 1], [1, 0.5]] },
        "rotation_degrees": [0, 90],
        "spin_degrees": { "start": [10, 20], "curve": [[0, 0], [1, 1]] },
        "color": [[0, [1, 0.5, 0, 1]], [1, [0.2, 0.1, 1, 1]]],
        "alpha": [[0, 1], [1, 0]],
    }));
    app.step(2, STEP);
    let instances = &app
        .app
        .world
        .get_resource::<ParticleDraws>()
        .unwrap()
        .instances;
    let bits = |part: fn(&phi_scene::ParticleInstance) -> [f32; 4]| -> Vec<[u32; 4]> {
        instances
            .iter()
            .map(|i| part(i).map(f32::to_bits))
            .collect()
    };
    assert_eq!(
        bits(|i| i.position_size),
        [
            [0x3e52_a4cd, 0xbd54_0ebd, 0x0000_0000, 0x3dbf_193b],
            [0x3e35_f5ff, 0xbd1f_658a, 0x0000_0000, 0x3e7f_7f91],
            [0x3e18_d38f, 0xbce3_d014, 0x0000_0000, 0x3e09_d95f],
            [0x3df6_7755, 0xbc97_664c, 0x0000_0000, 0x3e7d_a6a3],
            [0x3dba_58f0, 0xbc33_90ef, 0x0000_0000, 0x3e76_ba54],
            [0x3d7a_905d, 0xbbac_c8ed, 0x0000_0000, 0x3e41_f659],
            [0x3cfd_04fa, 0xbabe_02fd, 0x0000_0000, 0x3e13_8dd0],
            [0x0000_0000, 0x0000_0000, 0x0000_0000, 0x3e67_d3b6],
        ]
    );
    assert_eq!(
        bits(|i| i.color),
        [
            [0x3f63_45a5, 0x3ee3_45a5, 0x3e0f_a3c7, 0x3f5c_170e],
            [0x3f6a_8b78, 0x3eea_8b78, 0x3dd6_8d4c, 0x3f65_2e56],
            [0x3f6b_b902, 0x3eeb_b902, 0x3dca_c5ea, 0x3f66_a743],
            [0x3f70_1f0d, 0x3ef0_1f0d, 0x3d9e_c97a, 0x3f6c_26d1],
            [0x3f75_82f8, 0x3ef5_82f8, 0x3d51_c498, 0x3f72_e3b6],
            [0x3f79_71cb, 0x3ef9_71cb, 0x3d03_1c25, 0x3f77_ce3e],
            [0x3f7a_7030, 0x3efa_7030, 0x3cde_7880, 0x3f79_0c3c],
            [0x3f80_0000, 0x3f00_0000, 0x0000_0000, 0x3f80_0000],
        ]
    );
    let rotations: Vec<u32> = instances
        .iter()
        .map(|i| i.axis_rotation[3].to_bits())
        .collect();
    assert_eq!(
        rotations,
        [
            0x3f44_59c0,
            0x3e03_14e9,
            0x3f15_b57f,
            0x3fc7_dc12,
            0x3ed7_df67,
            0x3dcf_be21,
            0x3ef6_667a,
            0x3f0b_b470
        ]
    );
    assert_eq!(app.emitter(0).store().len(), 8);
}
