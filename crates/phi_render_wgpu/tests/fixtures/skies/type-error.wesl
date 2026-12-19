// A test sky with a type error in fn sky, on line 4: the sky gives a number, not a colour.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    return input.ray.x;
}
