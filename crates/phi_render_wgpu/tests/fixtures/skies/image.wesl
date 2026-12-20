// A test sky of the colour of its image param.
import phi::sky::SkyInput;

@group(3) @binding(11) var sky_map: texture_2d<f32>;
@group(3) @binding(15) var sky_sampler: sampler;

fn sky(input: SkyInput) -> vec3<f32> {
    return textureSample(sky_map, sky_sampler, vec2<f32>(0.5)).rgb;
}
