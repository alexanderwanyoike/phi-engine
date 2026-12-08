import super::camera_2d::cam;

struct InstanceIn {
    @location(0) pos_rot_z: vec4<f32>,      // x, y, rotation, z
    @location(1) scale_shape_em: vec4<f32>, // scale_x, scale_y, shape_id, emissive
    @location(2) color: vec4<f32>,          // linear r, g, b, a
    @location(3) uv_rect: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) local_uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) shape_id: f32,
    @location(3) emissive: f32,
    @location(4) image_uv: vec2<f32>,
    @location(5) @interpolate(flat) uv_rect: vec4<f32>,
};

fn sprite_vertex(vidx: u32, inst: InstanceIn) -> VertexOut {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0,  1.0),
    );
    let local = quad[vidx];
    let scaled = local * inst.scale_shape_em.xy;

    let c = cos(inst.pos_rot_z.z);
    let s = sin(inst.pos_rot_z.z);
    let rotated = vec2<f32>(
        scaled.x * c - scaled.y * s,
        scaled.x * s + scaled.y * c,
    );

    let world = inst.pos_rot_z.xy + rotated;
    let ndc = (world - cam.view_pos) / cam.half_size;

    var out: VertexOut;
    out.clip_pos = vec4<f32>(ndc, 0.0, 1.0);
    out.local_uv = local;
    out.color = inst.color;
    out.shape_id = inst.scale_shape_em.z;
    out.emissive = inst.scale_shape_em.w;
    let st = vec2<f32>((local.x + 1.0) * 0.5, (1.0 - local.y) * 0.5);
    out.uv_rect = inst.uv_rect;
    out.image_uv = mix(inst.uv_rect.xy, inst.uv_rect.zw, st);
    return out;
}
