//! Tests that fixed cases give the stated `f32` bits on the desktop, as
//! `crates/phi_scene/tests/world_transform_bits.rs` does for transforms. The expected values
//! come from the C arithmetic of Godot `rand_from_seed` and `idhash`, done again by hand. The
//! shape and force case comes from the same steps done again in numpy `float32`, with `sinf`,
//! `cosf`, `expf` and `cbrtf` as the rounded value of the `f64` function.

mod common;

use common::{ParticleApp, STEP};
use phi_core::Vec3;
use phi_particles::ParticleRng;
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
