import super::sun_shadow_uniform::SunShadowUniform;

@group(0) @binding(0) var<uniform> sun_shadow: SunShadowUniform;

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(2) model_0: vec4<f32>,
    @location(3) model_1: vec4<f32>,
    @location(4) model_2: vec4<f32>,
    @location(5) model_3: vec4<f32>,
) -> @builtin(position) vec4<f32> {
    let world = mat4x4<f32>(model_0, model_1, model_2, model_3) * vec4<f32>(position, 1.0);
    return sun_shadow.clip_from_world * world;
}
