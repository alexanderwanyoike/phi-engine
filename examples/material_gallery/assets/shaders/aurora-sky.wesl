// A night sky with bands of aurora above the horizon and fixed stars. It uses no time, so the
// sky light cubes draw one time.
import phi::sky::SkyInput;

struct Params {
    glow: vec4<f32>,
    starDensity: f32,
}
@group(3) @binding(10) var<uniform> params: Params;

fn hash(cell: vec3<f32>) -> f32 {
    return fract(sin(dot(cell, vec3<f32>(12.9898, 78.233, 37.719))) * 43758.5453);
}

fn sky(input: SkyInput) -> vec3<f32> {
    let up = clamp(input.ray.y, -1.0, 1.0);
    let night = mix(input.horizon.rgb, input.zenith.rgb, smoothstep(0.0, 0.6, up));
    // The bands curve with the direction around the vertical axis.
    let around = atan2(input.ray.x, -input.ray.z);
    let wave = 0.22 + 0.06 * sin(around * 3.0) + 0.03 * sin(around * 7.0 + 1.3);
    let band = exp(-pow((up - wave) / 0.07, 2.0)) * (0.6 + 0.4 * sin(around * 11.0));
    var colour = night + params.glow.rgb * max(band, 0.0) * 1.4;
    if !input.light_pass && up > 0.05 {
        let star = step(1.0 - params.starDensity, hash(floor(input.ray * 300.0)));
        colour += vec3<f32>(star * 1.5);
    }
    if up < 0.0 {
        colour = mix(input.horizon.rgb, vec3<f32>(0.01, 0.012, 0.02), smoothstep(0.0, -0.3, up));
    }
    return colour;
}
