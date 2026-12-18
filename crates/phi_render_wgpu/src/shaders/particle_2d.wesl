import super::camera_2d::cam;
import super::scene_color::scene_color;
import super::particle_look::{ParticleIn, quad_corner, particle_offset, particle_uv, particle_color};

struct ParticleOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv: vec2<f32>,
};

// A 2D particle is a flat quad in the screen plane, for billboard and flat alike.
@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, particle: ParticleIn) -> ParticleOut {
    let corner = quad_corner(vidx);
    let world = particle.position_size.xy + particle_offset(corner, particle);

    var out: ParticleOut;
    out.clip_pos = vec4<f32>((world - cam.view_pos) / cam.half_size, 0.0, 1.0);
    out.corner = corner;
    out.color = particle.color;
    out.uv = particle_uv(corner, particle);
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
