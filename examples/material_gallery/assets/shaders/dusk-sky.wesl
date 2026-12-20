// A 2D dusk sky with two rows of hills. The far hills move by a fifth of the camera move and
// the near hills by a half, so they move slower than the sprites.
import phi::sky::SkyInput;

struct Params {
    farHills: vec4<f32>,
    nearHills: vec4<f32>,
}
@group(3) @binding(10) var<uniform> params: Params;

// The world position of the pixel on a layer that moves by `speed` of the camera move.
fn layer(input: SkyInput, speed: f32) -> vec2<f32> {
    let camera = input.camera_position.xy;
    return input.world_xy - camera + camera * speed;
}

fn sky(input: SkyInput) -> vec3<f32> {
    let height = clamp((input.world_xy.y - input.camera_position.y + 4.0) / 8.0, 0.0, 1.0);
    var colour = mix(vec3<f32>(0.95, 0.42, 0.18), vec3<f32>(0.08, 0.06, 0.22), height);
    let far = layer(input, 0.2);
    if far.y < -0.5 + 0.6 * sin(far.x * 0.7) + 0.3 * sin(far.x * 1.9) {
        colour = params.farHills.rgb;
    }
    let near = layer(input, 0.5);
    if near.y < -1.6 + 0.4 * sin(near.x * 1.3 + 2.0) {
        colour = params.nearHills.rgb;
    }
    return colour;
}
