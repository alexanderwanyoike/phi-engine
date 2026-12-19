// A test sky that moves by a quarter of the camera move. It is white to the right of x = 0 in
// its own far plane, and black to the left.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    let camera = input.camera_position.xy;
    let far = input.world_xy - camera + camera * 0.25;
    return select(vec3<f32>(0.0), vec3<f32>(1.0), far.x > 0.0);
}
