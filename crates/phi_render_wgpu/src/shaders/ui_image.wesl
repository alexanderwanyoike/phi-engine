import super::color_grading::PostProcessUniform;
import super::tonemap::tone_map;

struct Screen {
    size: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> screen: Screen;

@group(1) @binding(0)
var<uniform> post: PostProcessUniform;

@group(2) @binding(0)
var image: texture_2d<f32>;
@group(2) @binding(1)
var image_sampler: sampler;

struct ImageIn {
    @location(0) rect: vec4<f32>,
    @location(1) tint: vec4<f32>,
    @location(2) render_texture: u32,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec4<f32>,
    @location(2) @interpolate(flat) render_texture: u32,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32, instance: ImageIn) -> VertexOut {
    var quad = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );
    let uv = quad[index];
    let pixel = instance.rect.xy + uv * instance.rect.zw;
    var out: VertexOut;
    out.clip_pos = vec4<f32>(pixel.x / screen.size.x * 2.0 - 1.0, 1.0 - pixel.y / screen.size.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    out.tint = instance.tint;
    out.render_texture = instance.render_texture;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let sampled = textureSample(image, image_sampler, in.uv);
    var color = sampled.rgb;
    if in.render_texture != 0u {
        // The interface draws after the scene tone map, but a render texture is still linear scene colour.
        color = tone_map(color * post.exposure, post.tonemap);
    }
    return vec4<f32>(color * in.tint.rgb, sampled.a * in.tint.a);
}
