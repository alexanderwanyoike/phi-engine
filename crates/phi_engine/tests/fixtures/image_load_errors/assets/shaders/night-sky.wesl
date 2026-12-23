// The test sky. It is green, so that no pixel of the gradient matches it, and its colour
// changes with the direction of the ray. The white image param checks sky textures on WebGL2.
import phi::sky::SkyInput;

@group(3) @binding(11) var sky_map: texture_2d<f32>;
@group(3) @binding(15) var sky_sampler: sampler;

fn sky(input: SkyInput) -> vec3<f32> {
    let white = textureSample(sky_map, sky_sampler, vec2<f32>(0.5)).rgb;
    return white * vec3<f32>(0.05, 0.5 + 0.3 * input.ray.x, 0.1 + 0.1 * input.ray.y);
}
