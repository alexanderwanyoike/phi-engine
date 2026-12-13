import super::scene_color::scene_color;

struct SkyUniform {
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    horizon_glow: vec4<f32>,
    inverse_sky: mat4x4<f32>,
    procedural: u32,
};

@group(0) @binding(0)
var<uniform> sky: SkyUniform;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );
    let p = positions[idx];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.9999, 1.0);
    out.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}

fn hash3(q: vec3<f32>) -> f32 {
    var a = fract(q * vec3<f32>(0.1031, 0.103, 0.0973));
    a += dot(a, a.yzx + 33.33);
    return fract((a.x + a.y) * a.z);
}

fn nebula(p: vec3<f32>) -> f32 {
    let q = floor(p);
    let t = fract(p);
    let w = t * t * (3.0 - 2.0 * t);
    let x = vec3<f32>(1, 0, 0);
    let y = vec3<f32>(0, 1, 0);
    let z = vec3<f32>(0, 0, 1);
    let lo = mix(mix(hash3(q), hash3(q + x), w.x),
                 mix(hash3(q + y), hash3(q + x + y), w.x), w.y);
    let hi = mix(mix(hash3(q + z), hash3(q + x + z), w.x),
                 mix(hash3(q + y + z), hash3(q + x + y + z), w.x), w.y);
    return mix(lo, hi, w.z);
}

fn stars(p: vec3<f32>, size: f32) -> f32 {
    let lum = hash3(floor(p));
    let offset = fract(p) - 0.5;
    return smoothstep(0.895, 1.0, lum) * exp(-dot(offset, offset) * size);
}

fn planet(ray: vec3<f32>, background: vec3<f32>) -> vec3<f32> {
    let seed = hash3(sky.horizon.rgb * 47.0);
    let axis = normalize(vec3<f32>(0.48 + seed * 0.22, 0.27 + seed * 0.057, -1.0));
    if dot(ray, axis) <= 0.9 {
        return background;
    }
    let east = normalize(cross(axis, vec3<f32>(0, 1, 0)));
    let north = cross(east, axis);
    let uv = vec2<f32>(dot(ray, east), dot(ray, north)) / (0.102 + seed * 0.042);
    let d = length(uv);
    var col = background + vec3<f32>(0.18, 0.065, 0.24) * exp(-abs(d - 1.0) * 8.0);
    if d < 1.0 {
        let n = vec3<f32>(uv, sqrt(1.0 - d * d));
        let sun = dot(n, normalize(vec3<f32>(-0.8, 0.48, -0.3)));
        let stripe = nebula(n * vec3<f32>(2, 18, 2) + n.x * 4.0);
        col = mix(vec3<f32>(0.018, 0.012, 0.071), vec3<f32>(0.49, 0.12, 0.21),
                  smoothstep(-0.075, 0.06, sun)) * (0.68 + stripe * 0.68);
        col += vec3<f32>(1.0, 0.45, 0.22) * pow(d, 22.0) * max(0.0, sun + 0.23);
    }
    let ring = length(vec2<f32>(uv.x * 0.94 + uv.y * 0.34, (uv.y * 0.94 - uv.x * 0.34) * 5.8));
    if (d > 1.0 || uv.y < uv.x * 0.36) && ((ring > 1.30 && ring < 1.68) || (ring > 1.78 && ring < 1.82)) {
        col = mix(col, vec3<f32>(0.97, 0.46, 0.31), 0.46 + 0.15 * sin(ring * 80.0));
    }
    return col;
}

fn space(ray: vec3<f32>) -> vec3<f32> {
    let clouds = nebula(ray * 6.0) * 0.5 + nebula(ray * 14.0) * 0.29
               + nebula(ray * 37.0) * 0.14 + nebula(ray * 93.0) * 0.07;
    let latitude = dot(ray, normalize(vec3<f32>(-0.45, 1.0, 0.18))) + 0.28 * (clouds - 0.5);
    let haze = exp(-abs(latitude) * 9.0);
    let dust = smoothstep(0.36, 0.74, clouds) * haze;
    var col = sky.zenith.rgb * 0.24 + sky.horizon.rgb * 0.34 * exp(-abs(ray.y + 0.09) * 10.0);
    col += mix(vec3<f32>(0.12, 0.026, 0.34), vec3<f32>(0.025, 0.42, 0.54),
               smoothstep(0.34, 0.64, clouds)) * dust;
    col += vec3<f32>(0.52, 0.17, 0.62) * exp(-abs(latitude) * 32.0) * dust;
    col += vec3<f32>(0.69, 0.84, 1.0) * (stars(ray * 72.0, 93.0) * 2.3
                                     + stars(ray * 174.0, 39.0) * (0.29 + 0.95 * haze));
    return planet(ray, col);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    if sky.procedural != 0u {
        let ndc = in.uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);
        let ray = sky.inverse_sky * vec4<f32>(ndc, 0.5, 1.0);
        return scene_color(space(normalize(ray.xyz)), 1.0, in.pos.xy);
    }
    // Rich stylized horizon-to-zenith atmospheric gradient
    let h = clamp(1.0 - in.uv.y, 0.0, 1.0);
    let curve = pow(h, 0.65);
    var col = mix(sky.horizon.rgb, sky.zenith.rgb, curve);

    let band = exp(-abs(in.uv.y - 0.52) * 7.5);
    col += sky.horizon_glow.rgb * band;
    return scene_color(col, 1.0, in.pos.xy);
}
