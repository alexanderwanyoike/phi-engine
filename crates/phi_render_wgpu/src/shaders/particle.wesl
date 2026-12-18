import super::view::{scene, fog_amount};
import super::scene_color::scene_color;
import super::shape_sdf::shape_distance;

// The layout of `ParticleInstance` in `phi_scene`.
struct ParticleIn {
    @location(0) position_size: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) axis_rotation: vec4<f32>,
    @location(3) frame_u: vec4<f32>,
};

struct ParticleOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) world_pos: vec3<f32>,
};

struct ParticleDraw {
    emissive: f32,
    // The `Shape2D` index, or -1 for an image.
    shape: i32,
};

@group(2) @binding(0)
var image_texture: texture_2d<f32>;
@group(2) @binding(1)
var image_sampler: sampler;

@group(3) @binding(0)
var<uniform> draw: ParticleDraw;

@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, particle: ParticleIn) -> ParticleOut {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );
    let corner = quad[vidx];
    let c = cos(particle.axis_rotation.w);
    let s = sin(particle.axis_rotation.w);
    let turned = vec2<f32>(corner.x * c - corner.y * s, corner.x * s + corner.y * c);
    // A symmetric projection only scales the camera right and up axes, so the first two rows
    // of the view projection give them for each view.
    let m = scene.view_proj;
    let right = normalize(vec3<f32>(m[0][0], m[1][0], m[2][0]));
    let up = normalize(vec3<f32>(m[0][1], m[1][1], m[2][1]));
    let half_size = particle.position_size.w * 0.5;
    let world = particle.position_size.xyz + (right * turned.x + up * turned.y) * half_size;

    var out: ParticleOut;
    out.clip_pos = scene.view_proj * vec4<f32>(world, 1.0);
    out.corner = corner;
    out.color = particle.color;
    out.world_pos = world;
    return out;
}

// The colour and alpha of the particle at this pixel, not multiplied by alpha.
fn particle_color(in: ParticleOut) -> vec4<f32> {
    let uv = vec2<f32>((in.corner.x + 1.0) * 0.5, (1.0 - in.corner.y) * 0.5);
    let texel = textureSample(image_texture, image_sampler, uv);
    var alpha = in.color.a * texel.a;
    if (draw.shape >= 0) {
        let d = shape_distance(in.corner, draw.shape);
        let aa = max(fwidth(d), 0.015);
        alpha *= 1.0 - smoothstep(-aa, aa, d);
    }
    return vec4<f32>(in.color.rgb * texel.rgb * draw.emissive, alpha);
}

@fragment
fn fs_main(in: ParticleOut) -> @location(0) vec4<f32> {
    let color = particle_color(in);
    // The add blend adds the colour times its alpha to the scene. Fog hides the light that
    // the particle adds, so the colour fades to 0.
    let fade = 1.0 - fog_amount(in.world_pos);
    return scene_color(color.rgb * color.a * fade, color.a, in.clip_pos.xy);
}

// Standard tone maps the colour before the alpha blend, as for transparent meshes.
@fragment
fn fs_alpha(in: ParticleOut) -> @location(0) vec4<f32> {
    let color = particle_color(in);
    let rgb = mix(color.rgb, scene.fog_color.rgb, fog_amount(in.world_pos));
    return scene_color(rgb, color.a, in.clip_pos.xy);
}
