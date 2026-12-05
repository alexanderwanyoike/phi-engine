/// The first Full bloom target has half the width and height of the output.
pub const FULL_BLOOM_FIRST_MIP_DIVISOR: u32 = 2;

/// Number of bloom mip levels in the Full filter.
pub const FULL_BLOOM_MIP_COUNT: usize = 5;

/// Radius of the bloom tent filter in source texels.
pub const BLOOM_FILTER_RADIUS: f32 = 1.25;
