// Based on Bevy 0.18.1 (MIT or Apache-2.0), light_probe/environment_filter.wgsl and
// render/utils.wgsl. See THIRD_PARTY.md.
// The normal-aligned GGX sampling follows Karis, Real Shading in Unreal Engine 4 (2013).
// https://blog.selfshadow.com/publications/s2013-shading-course/karis/s2013_pbs_epic_notes_v2.pdf

struct Face {
    direction: vec4<f32>,
    right: vec4<f32>,
    down: vec4<f32>,
    roughness: f32,
    samples: u32,
    padding: vec2<u32>,
};
struct Sky {
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    glow: vec4<f32>,
    scale: vec4<f32>,
};
@group(0) @binding(0) var<uniform> face: Face;
@group(1) @binding(0) var<uniform> sky: Sky;
@group(2) @binding(0) var source_cube: texture_cube<f32>;
@group(2) @binding(1) var source_sampler: sampler;

const PI = 3.14159265359;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOut {
    let vertices = array<vec2<f32>, 3>(vec2<f32>(-1.0,-1.0), vec2<f32>(3.0,-1.0), vec2<f32>(-1.0,3.0));
    let p = vertices[index];
    return VertexOut(vec4<f32>(p, 0.0, 1.0), vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5));
}

fn direction(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * 2.0 - 1.0;
    return normalize(face.direction.xyz + face.right.xyz * p.x + face.down.xyz * p.y);
}

@fragment
fn fs_sky(in: VertexOut) -> @location(0) vec4<f32> {
    let d = direction(in.uv);
    let height = clamp(d.y, 0.0, 1.0);
    let glow = exp(-abs(d.y) * 7.5);
    let color = mix(sky.horizon.rgb, sky.zenith.rgb, pow(height, 0.65)) + sky.glow.rgb * glow;
    return vec4<f32>(max(color, vec3<f32>(0.0)) / sky.scale.x, 1.0);
}

fn hammersley(i: u32, n: u32) -> vec2<f32> {
    // The 64-sample bound needs only six bits of the Van der Corput radical inverse.
    let bits = ((i & 1u) << 5u) | ((i & 2u) << 3u) | ((i & 4u) << 1u)
        | ((i & 8u) >> 1u) | ((i & 16u) >> 3u) | ((i & 32u) >> 5u);
    return vec2<f32>(f32(i) / f32(n), f32(bits) / 64.0);
}

fn tangent_basis(normal: vec3<f32>) -> mat3x3<f32> {
    let helper = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(normal.z) > 0.999);
    let tangent = normalize(cross(helper, normal));
    return mat3x3<f32>(tangent, cross(normal, tangent), normal);
}

@fragment
fn fs_diffuse(in: VertexOut) -> @location(0) vec4<f32> {
    let basis = tangent_basis(direction(in.uv));
    var sum = vec3<f32>(0.0);
    for (var i = 0u; i < 64u; i += 1u) {
        if i >= face.samples { break; }
        let xi = hammersley(i, face.samples);
        let phi = 2.0 * PI * xi.y;
        let r = sqrt(xi.x);
        let sample_dir = basis * vec3<f32>(r * cos(phi), r * sin(phi), sqrt(1.0 - xi.x));
        sum += textureSampleLevel(source_cube, source_sampler, sample_dir, 0.0).rgb;
    }
    return vec4<f32>(sum / f32(face.samples), 1.0);
}

@fragment
fn fs_specular(in: VertexOut) -> @location(0) vec4<f32> {
    let normal = direction(in.uv);
    let roughness = face.roughness * face.roughness;
    if roughness < 0.01 {
        return textureSampleLevel(source_cube, source_sampler, normal, 0.0);
    }
    let basis = tangent_basis(normal);
    var sum = vec3<f32>(0.0);
    var weight = 0.0;
    // With V=N, GGX half-vector importance sampling has a closed form.
    for (var i = 0u; i < 64u; i += 1u) {
        if i >= face.samples { break; }
        let xi = hammersley(i, face.samples);
        let phi = 2.0 * PI * xi.x;
        let cos_theta = sqrt((1.0 - xi.y) / (1.0 + (roughness * roughness - 1.0) * xi.y));
        let sin_theta = sqrt(max(1.0 - cos_theta * cos_theta, 0.0));
        let half_vector = basis * vec3<f32>(cos(phi) * sin_theta, sin(phi) * sin_theta, cos_theta);
        let light = reflect(-normal, half_vector);
        let n_dot_l = max(dot(normal, light), 0.0);
        if n_dot_l > 0.0 {
            // Bevy's Smith geometric term for NdotV=1.
            let k = roughness * 0.5;
            let g = n_dot_l / (n_dot_l * (1.0 - k) + k);
            let sample_weight = n_dot_l * g;
            sum += textureSampleLevel(source_cube, source_sampler, light, 0.0).rgb * sample_weight;
            weight += sample_weight;
        }
    }
    return vec4<f32>(sum / max(weight, 0.0001), 1.0);
}
