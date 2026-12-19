// A test sky with two colours: red where the ray goes to +X and blue where it goes to -X.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    return select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), input.ray.x > 0.0);
}
