import super::view::{scene, fog_amount};
import super::scene_color::scene_color;
import super::particle_soft::soft_fade;
import super::particle_look::{
    ParticleIn, RibbonIn, QUAD_FLAT, MIN_SQUARED_LENGTH, draw, quad_corner, particle_offset,
    is_streak, streak_offset, particle_uv, particle_color, ribbon_point, ribbon_uv,
    ribbon_shape_corner,
};

struct ParticleOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) world_pos: vec3<f32>,
    @location(3) uv: vec4<f32>,
};

// The camera right axis for `row` 0 and up axis for `row` 1, in world space. A symmetric
// projection only scales these axes, so the rows of the view projection give them for each
// view.
fn camera_axis(row: u32) -> vec3<f32> {
    let m = scene.view_proj;
    return normalize(vec3<f32>(m[0][row], m[1][row], m[2][row]));
}

@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, particle: ParticleIn) -> ParticleOut {
    let corner = quad_corner(vidx);
    let offset = particle_offset(corner, particle);
    let right = camera_axis(0u);
    let up = camera_axis(1u);
    let centre = particle.position_size.xyz;
    var world = centre + right * offset.x + up * offset.y;
    if (draw.kind == QUAD_FLAT) {
        world = centre + draw.flat_x.xyz * offset.x + draw.flat_y.xyz * offset.y;
    } else if (is_streak(particle)) {
        // The streak turns around its axis to face the camera.
        var side = cross(normalize(particle.axis_rotation.xyz), scene.camera_pos.xyz - centre);
        if (dot(side, side) <= MIN_SQUARED_LENGTH) {
            side = right;
        }
        world = centre + streak_offset(corner, particle, normalize(side));
    }

    var out: ParticleOut;
    out.clip_pos = scene.view_proj * vec4<f32>(world, 1.0);
    out.corner = corner;
    out.color = particle.color;
    out.uv = particle_uv(corner, particle);
    out.world_pos = world;
    return out;
}

// A ribbon segment faces the camera: its side is normal to the tangent and to the direction
// to the camera, so the strip shows in each view.
@vertex
fn vs_ribbon(@builtin(vertex_index) vidx: u32, segment: RibbonIn) -> ParticleOut {
    let corner = quad_corner(vidx);
    let point = ribbon_point(corner, segment);
    var side = cross(point.tangent, scene.camera_pos.xyz - point.position);
    if (dot(side, side) <= MIN_SQUARED_LENGTH) {
        side = camera_axis(1u);
    }
    let world = point.position + normalize(side) * corner.y * point.half_width;

    var out: ParticleOut;
    out.clip_pos = scene.view_proj * vec4<f32>(world, 1.0);
    out.corner = ribbon_shape_corner(corner);
    out.color = point.color;
    out.uv = ribbon_uv(corner, point);
    out.world_pos = world;
    return out;
}

// The colour of the particle with the soft fade in its alpha. The colour comes first, because
// its derivatives need all pixels of the quad.
fn faded_color(in: ParticleOut) -> vec4<f32> {
    let color = particle_color(in.corner, in.uv, in.color);
    let soft = soft_fade(in.clip_pos);
    if (soft <= 0.0) {
        discard;
    }
    return vec4<f32>(color.rgb, color.a * soft);
}

@fragment
fn fs_main(in: ParticleOut) -> @location(0) vec4<f32> {
    let color = faded_color(in);
    // The add blend adds the colour times its alpha to the scene. Fog hides the light that
    // the particle adds, so the colour fades to 0.
    let fade = 1.0 - fog_amount(in.world_pos);
    return scene_color(color.rgb * color.a * fade, color.a, in.clip_pos.xy);
}

// Standard tone maps the colour before the alpha blend, as for transparent meshes.
@fragment
fn fs_alpha(in: ParticleOut) -> @location(0) vec4<f32> {
    let color = faded_color(in);
    let rgb = mix(color.rgb, scene.fog_color.rgb, fog_amount(in.world_pos));
    return scene_color(rgb, color.a, in.clip_pos.xy);
}
