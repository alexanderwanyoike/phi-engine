struct HudRectInstance {
    @location(0) rect: vec4<f32>,  // x, y, width, height in NDC (-1..1)
    @location(1) color: vec4<f32>, // linear r, g, b, a
};

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vidx: u32, inst: HudRectInstance) -> VertexOut {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );
    let uv = quad[vidx];
    let ndc = inst.rect.xy + uv * inst.rect.zw;
    var out: VertexOut;
    out.pos = vec4<f32>(ndc, 0.0, 1.0);
    out.color = inst.color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return in.color;
}
