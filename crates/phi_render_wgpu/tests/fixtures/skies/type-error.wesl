// A test sky with a type error on line 5: the sky gives a number, not a colour.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    return input.ray.x;
}
