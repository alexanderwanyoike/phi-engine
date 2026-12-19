import super::camera_2d::cam;
import super::scene_color::scene_color;
import super::particle_look::{
    ParticleIn, RibbonIn, MIN_SQUARED_LENGTH, quad_corner, particle_offset, is_streak,
    streak_offset, particle_uv, particle_color, ribbon_point, ribbon_uv, ribbon_shape_corner,
};

struct ParticleOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv: vec4<f32>,
};

// A 2D particle is a quad in the screen plane. `phi_particles` gives a flat 2D draw as a
// billboard.
@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, particle: ParticleIn) -> ParticleOut {
    let corner = quad_corner(vidx);
    var offset = particle_offset(corner, particle);
    if (is_streak(particle)) {
        let along = normalize(particle.axis_rotation.xy);
        offset = streak_offset(corner, particle, vec3<f32>(along.y, -along.x, 0.0)).xy;
    }
    let world = particle.position_size.xy + offset;

    var out: ParticleOut;
    out.clip_pos = vec4<f32>((world - cam.view_pos) / cam.half_size, 0.0, 1.0);
    out.corner = corner;
    out.color = particle.color;
    out.uv = particle_uv(corner, particle);
    return out;
}

// The side of a 2D ribbon is its tangent turned by 90 degrees.
@vertex
fn vs_ribbon(@builtin(vertex_index) vidx: u32, segment: RibbonIn) -> ParticleOut {
    let corner = quad_corner(vidx);
    let point = ribbon_point(corner, segment);
    var side = vec2<f32>(-point.tangent.y, point.tangent.x);
    if (dot(side, side) <= MIN_SQUARED_LENGTH) {
        side = vec2<f32>(0.0, 1.0);
    }
    let world = point.position.xy + normalize(side) * corner.y * point.half_width;

    var out: ParticleOut;
    out.clip_pos = vec4<f32>((world - cam.view_pos) / cam.half_size, 0.0, 1.0);
    out.corner = ribbon_shape_corner(corner);
    out.color = point.color;
    out.uv = ribbon_uv(corner, point);
    return out;
}

@fragment
fn fs_main(in: ParticleOut) -> @location(0) vec4<f32> {
    let color = particle_color(in.corner, in.uv, in.color);
    return scene_color(color.rgb * color.a, color.a, in.clip_pos.xy);
}

@fragment
fn fs_alpha(in: ParticleOut) -> @location(0) vec4<f32> {
    let color = particle_color(in.corner, in.uv, in.color);
    return scene_color(color.rgb, color.a, in.clip_pos.xy);
}
