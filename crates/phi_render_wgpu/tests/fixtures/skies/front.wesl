// A test sky with one bright side: red where the ray goes to +Z, and black elsewhere.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    return select(vec3<f32>(0.0), vec3<f32>(1.0, 0.0, 0.0), input.ray.z > 0.5);
}
