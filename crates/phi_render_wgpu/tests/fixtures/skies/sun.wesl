// A test sky that draws its sun: red within about 25 degrees of the sun, and black elsewhere.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    return select(vec3<f32>(0.0), vec3<f32>(1.0, 0.0, 0.0), dot(input.ray, input.sun_direction) > 0.9);
}
