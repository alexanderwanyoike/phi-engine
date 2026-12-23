// The sky shader of the material. The material only loads in the test, so the picture of
// this shader is not checked.
import phi::sky::SkyInput;

@group(3) @binding(11) var sky_map: texture_2d<f32>;
@group(3) @binding(15) var sky_sampler: sampler;

fn sky(input: SkyInput) -> vec3<f32> {
    let white = textureSample(sky_map, sky_sampler, vec2<f32>(0.5)).rgb;
    return white * vec3<f32>(0.05, 0.5 + 0.3 * input.ray.x, 0.1 + 0.1 * input.ray.y);
}
