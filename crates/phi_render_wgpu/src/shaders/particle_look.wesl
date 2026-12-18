import super::shape_sdf::shape_distance;

// The layout of `ParticleInstance` in `phi_scene`.
struct ParticleIn {
    @location(0) position_size: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) axis_rotation: vec4<f32>,
    @location(3) frame_u: vec4<f32>,
};

// The kinds of `ParticleQuadKind`, as `ParticleDrawUniform` gives them.
const QUAD_VELOCITY: u32 = 1u;
const QUAD_FLAT: u32 = 2u;

// A shorter stretch axis, or a streak side, cannot be normalized safely. Basic uses the same
// value in `particle_axes.rs`.
const MIN_SQUARED_LENGTH: f32 = 1e-12;

struct ParticleDraw {
    emissive: f32,
    // The `Shape2D` index, or -1 for an image.
    shape: i32,
    // The columns and rows of the flipbook grid, or 1 by 1 with no flipbook.
    grid: vec2<f32>,
    kind: u32,
    // The X and Y axes of a flat draw, in world space.
    flat_x: vec4<f32>,
    flat_y: vec4<f32>,
};

@group(2) @binding(0)
var image_texture: texture_2d<f32>;
@group(2) @binding(1)
var image_sampler: sampler;

@group(3) @binding(0)
var<uniform> draw: ParticleDraw;

// The corner of the quad for this vertex, from -1 to 1.
fn quad_corner(vidx: u32) -> vec2<f32> {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );
    return quad[vidx];
}

// The corner turned by the rotation of the particle and scaled to half its size.
fn particle_offset(corner: vec2<f32>, particle: ParticleIn) -> vec2<f32> {
    let c = cos(particle.axis_rotation.w);
    let s = sin(particle.axis_rotation.w);
    let turned = vec2<f32>(corner.x * c - corner.y * s, corner.x * s + corner.y * c);
    return turned * particle.position_size.w * 0.5;
}

// For a velocity draw, the corner along the side and the stretch axis of the particle, with
// a length of `size + |axis|` along the axis. `side` is a unit vector normal to the axis.
fn streak_offset(corner: vec2<f32>, particle: ParticleIn, side: vec3<f32>) -> vec3<f32> {
    let axis = particle.axis_rotation.xyz;
    let size = particle.position_size.w;
    return side * corner.x * size * 0.5 + normalize(axis) * corner.y * (size + length(axis)) * 0.5;
}

// True for a velocity draw of a moving particle. A particle at rest draws as a billboard.
fn is_streak(particle: ParticleIn) -> bool {
    let axis = particle.axis_rotation.xyz;
    return draw.kind == QUAD_VELOCITY && dot(axis, axis) > MIN_SQUARED_LENGTH;
}

// The image position of the corner in the flipbook frame of the particle. Frames go along
// the rows from the top left cell.
fn particle_uv(corner: vec2<f32>, particle: ParticleIn) -> vec2<f32> {
    let uv = vec2<f32>((corner.x + 1.0) * 0.5, (1.0 - corner.y) * 0.5);
    // Integer division is exact. Float division may be 2.5 ULP off in WGSL, and then the
    // floor of 6 / 3 can be 1.
    let frame = u32(particle.frame_u.x + 0.5);
    let columns = u32(draw.grid.x);
    let cell = vec2<f32>(f32(frame % columns), f32(frame / columns));
    return (uv + cell) / draw.grid;
}

// The colour and alpha of the particle at this pixel, not multiplied by alpha.
fn particle_color(corner: vec2<f32>, uv: vec2<f32>, color: vec4<f32>) -> vec4<f32> {
    let texel = textureSample(image_texture, image_sampler, uv);
    var alpha = color.a * texel.a;
    if (draw.shape >= 0) {
        let d = shape_distance(corner, draw.shape);
        let aa = max(fwidth(d), 0.015);
        alpha *= 1.0 - smoothstep(-aa, aa, d);
    }
    return vec4<f32>(color.rgb * texel.rgb * draw.emissive, alpha);
}
