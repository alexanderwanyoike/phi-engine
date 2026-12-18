import super::sprite_geometry::{InstanceIn, VertexOut, sprite_vertex};
import super::scene_color::scene_color;
import super::shape_sdf::shape_distance;

@id(0) override hot_core_scale: f32;
@id(1) override hot_core_emissive_boost: f32;

@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, inst: InstanceIn) -> VertexOut {
    return sprite_vertex(vidx, inst);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let p = in.local_uv;
    let shape = i32(round(in.shape_id));

    let d = shape_distance(p, shape);

    let aa = max(fwidth(d), 0.015);
    let fill_alpha = 1.0 - smoothstep(-aa, aa, d);

    // Subtle soft outer halo that cleanly fades to zero before quad borders (zero clipping seams)
    let quad_edge = max(abs(p.x), abs(p.y));
    let edge_fade = 1.0 - smoothstep(0.70, 0.98, quad_edge);
    let halo = exp(-max(d, 0.0) * 7.5) * 0.28 * edge_fade * clamp(in.emissive - 0.8, 0.0, 2.0);
    let alpha = clamp(fill_alpha + halo, 0.0, 1.0) * in.color.a;
    if (alpha < 0.002) {
        discard;
    }

    // Hot luminous inner core so emissive neon shapes pop like real light tubes
    let inner_core = smoothstep(0.0, -0.38, d);
    let base_rgb = in.color.rgb * in.emissive;
    let hot_core = mix(base_rgb, base_rgb * hot_core_scale + vec3<f32>(hot_core_emissive_boost) * max(in.emissive - 1.0, 0.0), inner_core * 0.45);

    // Keep sprite coverage separate from the color on both levels.
    return scene_color(hot_core, alpha, in.clip_pos.xy);
}
