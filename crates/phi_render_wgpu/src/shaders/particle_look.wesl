import super::shape_sdf::shape_distance;

// The layout of `ParticleInstance` in `phi_scene`.
struct ParticleIn {
    @location(0) position_size: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) axis_rotation: vec4<f32>,
    @location(3) frame_u: vec4<f32>,
};

// A ribbon segment from point `a` to point `b`. The instance buffer binds twice, so `b` is the
// point after `a`.
struct RibbonIn {
    @location(0) a_position_width: vec4<f32>,
    @location(1) a_color: vec4<f32>,
    @location(2) a_tangent: vec4<f32>,
    @location(3) a_frame_u: vec4<f32>,
    @location(4) b_position_width: vec4<f32>,
    @location(5) b_color: vec4<f32>,
    @location(6) b_tangent: vec4<f32>,
    @location(7) b_frame_u: vec4<f32>,
};

struct RibbonPoint {
    position: vec3<f32>,
    half_width: f32,
    color: vec4<f32>,
    tangent: vec3<f32>,
    u: f32,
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
    // The `soft_distance` and the near and far planes of the camera. A distance of 0 gives hard
    // edges.
    soft: vec4<f32>,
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

// The image position of the corner in the flipbook frame of the particle (xy), and the cell
// of that frame (zw). Frames go along the rows from the top left cell.
fn particle_uv(corner: vec2<f32>, particle: ParticleIn) -> vec4<f32> {
    let uv = vec2<f32>((corner.x + 1.0) * 0.5, (1.0 - corner.y) * 0.5);
    // Integer division is exact. Float division may be 2.5 ULP off in WGSL, and then the
    // floor of 6 / 3 can be 1.
    let frame = u32(particle.frame_u.x + 0.5);
    let columns = u32(draw.grid.x);
    let cell = vec2<f32>(f32(frame % columns), f32(frame / columns));
    return vec4<f32>((uv + cell) / draw.grid, cell);
}

// The colour and alpha of the particle at this pixel, not multiplied by alpha.
fn particle_color(corner: vec2<f32>, uv: vec4<f32>, color: vec4<f32>) -> vec4<f32> {
    // With MSAA, an edge pixel runs at its centre, which can be outside the quad, and a smooth
    // filter reads the next texel. So the sample stays half a texel of the full-size image
    // inside the frame cell. This stops the bleed only at mip level 0. At a lower mip level a
    // texel is larger, so a smooth flipbook can still blend in some of the next cell. The
    // gradients of the position before the clamp keep the mip level.
    let inset = 0.5 / vec2<f32>(textureDimensions(image_texture));
    let low = uv.zw / draw.grid + inset;
    let high = (uv.zw + 1.0) / draw.grid - inset;
    let texel = textureSampleGrad(
        image_texture,
        image_sampler,
        clamp(uv.xy, low, high),
        dpdx(uv.xy),
        dpdy(uv.xy),
    );
    var alpha = color.a * texel.a;
    if (draw.shape >= 0) {
        let d = shape_distance(corner, draw.shape);
        let aa = max(fwidth(d), 0.015);
        alpha *= 1.0 - smoothstep(-aa, aa, d);
    }
    return vec4<f32>(color.rgb * texel.rgb * draw.emissive, alpha);
}

// The point of a ribbon corner, `a` at the corner x of -1 and `b` at 1.
fn ribbon_point(corner: vec2<f32>, segment: RibbonIn) -> RibbonPoint {
    if (corner.x < 0.0) {
        return RibbonPoint(
            segment.a_position_width.xyz,
            segment.a_position_width.w * 0.5,
            segment.a_color,
            segment.a_tangent.xyz,
            segment.a_frame_u.y,
        );
    }
    return RibbonPoint(
        segment.b_position_width.xyz,
        segment.b_position_width.w * 0.5,
        segment.b_color,
        segment.b_tangent.xyz,
        segment.b_frame_u.y,
    );
}

// The image position of a ribbon corner (xy), in the one cell of a ribbon draw (zw). The `u`
// goes along the whole ribbon and the `v` across it.
fn ribbon_uv(corner: vec2<f32>, point: RibbonPoint) -> vec4<f32> {
    return vec4<f32>(point.u, (1.0 - corner.y) * 0.5, 0.0, 0.0);
}

// A shape gives the profile across a ribbon, so the fragment reads the shape on its centre
// line.
fn ribbon_shape_corner(corner: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(0.0, corner.y);
}
