// The 2D test sky moves by a quarter of the camera move. It is green right of its edge and blue
// left of it. With the camera at x = 4, the edge is at world x = 3. The gradient sky has no pixel
// of either colour.
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    let camera = input.camera_position.xy;
    let far = input.world_xy - camera + camera * 0.25;
    if far.x > 0.0 {
        return vec3<f32>(0.05, 0.6, 0.1);
    }
    return vec3<f32>(0.05, 0.1, 0.6);
}
