// A test sky with two colours: green where the ray goes to +Z and blue where it goes to -Z.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    return select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 1.0, 0.0), input.ray.z > 0.0);
}
