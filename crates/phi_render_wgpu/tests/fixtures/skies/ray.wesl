// A test sky. The colour of each pixel is the direction of its ray.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    return input.ray * 0.5 + vec3<f32>(0.5);
}
