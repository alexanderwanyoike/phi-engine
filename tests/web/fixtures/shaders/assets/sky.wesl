// The test sky. It is green, so that no pixel of the gradient matches it, and its colour
// changes with the direction of the ray.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    return vec3<f32>(0.05, 0.5 + 0.3 * input.ray.x, 0.1 + 0.1 * input.ray.y);
}
