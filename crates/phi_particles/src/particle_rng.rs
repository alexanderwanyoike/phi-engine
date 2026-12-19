use phi_scene::ParticleRange;

/// The seeded random source of the particles, so that a seed and a step count give the same
/// particles on each target.
///
/// `hash` and `next_f32` copy `idhash` and `rand_from_seed` of Godot 4.5
/// `scene/3d/cpu_particles_3d.cpp` (MIT, Copyright (c) 2014-present Godot Engine contributors).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticleRng {
    seed: u32,
}

impl ParticleRng {
    pub fn new(seed: u32) -> Self {
        Self { seed }
    }

    pub fn hash(x: u32) -> u32 {
        let x = ((x >> 16) ^ x).wrapping_mul(0x045d_9f3b);
        let x = ((x >> 16) ^ x).wrapping_mul(0x045d_9f3b);
        (x >> 16) ^ x
    }

    /// The Park-Miller generator. A value from 0 to 1.
    pub fn next_f32(&mut self) -> f32 {
        // Godot casts the seed to a C int. The wrapping operations give the same bits as its
        // two's complement arithmetic, also where the C code overflows.
        let mut s = self.seed as i32;
        if s == 0 {
            s = 305_420_679;
        }
        let k = s / 127_773;
        s = 16_807_i32
            .wrapping_mul(s - k * 127_773)
            .wrapping_sub(2_836_i32.wrapping_mul(k));
        if s < 0 {
            s = s.wrapping_add(2_147_483_647);
        }
        self.seed = s as u32;
        (f64::from(self.seed % 65_536) / 65_535.0) as f32
    }

    pub(crate) fn range(&mut self, range: ParticleRange) -> f32 {
        range.min + (range.max - range.min) * self.next_f32()
    }
}
