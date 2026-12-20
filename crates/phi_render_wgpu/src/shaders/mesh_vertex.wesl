// Bevy 0.20.0 skinning.wesl (MIT or Apache-2.0): blend the four
// joint matrices in world space, then use the inverse transpose for normals.
struct MeshVertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(10) color: vec4<f32>,
    @location(11) uv_smooth_normal: vec4<f32>,
    @location(12) tangent: vec4<f32>,
    @if(skinned) @location(14) joints: vec4<u32>,
    @if(skinned) @location(15) weights: vec4<f32>,
};

struct SkinIn {
    joints: vec4<u32>,
    weights: vec4<f32>,
};

struct MeshWorld {
    position: vec3<f32>,
    normal: vec3<f32>,
    smooth_normal: vec3<f32>,
    tangent: vec4<f32>,
};

@if(skinned && full_level)
@group(0) @binding(5) var<storage, read> joint_matrices: array<mat4x4<f32>>;

@if(skinned && !full_level)
@group(0) @binding(5) var<uniform> joint_matrices: array<mat4x4<f32>, 256>;

fn skin_in(v: MeshVertexIn) -> SkinIn {
    @if(skinned) { return SkinIn(v.joints, v.weights); }
    @if(!skinned) { return SkinIn(vec4<u32>(0), vec4<f32>(0.0)); }
}

fn max_component(v: vec3<f32>) -> f32 {
    return max(v.x, max(v.y, v.z));
}

fn world_normal(normal: vec3<f32>, basis: mat3x3<f32>) -> vec3<f32> {
    // A common positive scale preserves the normal direction and bounds the cross products.
    let basis_scale = max_component(max(abs(basis[0]), max(abs(basis[1]), abs(basis[2]))));
    if basis_scale > 0.0 {
        let x = basis[0] / basis_scale;
        let y = basis[1] / basis_scale;
        let z = basis[2] / basis_scale;
        let cofactors = mat3x3<f32>(cross(y, z), cross(z, x), cross(x, y));
        let determinant = dot(x, cofactors[0]);
        let direction = cofactors * normal;
        let normal_scale = max_component(abs(direction));
        if determinant != 0.0 && normal_scale > 0.0 {
            // Rescaling before normalization prevents a tiny squared length after a shear.
            return normalize((direction / normal_scale) * sign(determinant));
        }
    }

    @if(skinned) {
        return vec3<f32>(0.0);
    }
    @if(!skinned) {
    // A singular basis has no inverse. Keep the existing normal rule for rigid meshes.
    let inv_scale = vec3<f32>(
        1.0 / max(length(basis[0]), 0.0001),
        1.0 / max(length(basis[1]), 0.0001),
        1.0 / max(length(basis[2]), 0.0001),
    );
    let normal_basis = mat3x3<f32>(
        basis[0] * inv_scale.x * inv_scale.x,
        basis[1] * inv_scale.y * inv_scale.y,
        basis[2] * inv_scale.z * inv_scale.z,
    );
    return normalize(normal_basis * normal);
    }
}


// Octahedral decoding from Cigolle et al., JCGT 2014.
fn decode_smooth_normal(encoded: vec2<f32>) -> vec3<f32> {
    let z = 1.0 - abs(encoded.x) - abs(encoded.y);
    var xy = encoded;
    if z < 0.0 {
        let sign_xy = select(vec2<f32>(-1.0), vec2<f32>(1.0), xy >= vec2<f32>(0.0));
        xy = (vec2<f32>(1.0) - abs(xy.yx)) * sign_xy;
    }
    return normalize(vec3<f32>(xy, z));
}

// Bevy 0.18.1 mesh_functions.wgsl mesh_tangent_local_to_world (MIT or Apache 2.0). The sign
// of the basis determinant keeps the bitangent of a mirrored transform on the mapped side.
fn world_tangent(tangent: vec4<f32>, basis: mat3x3<f32>) -> vec4<f32> {
    if all(tangent == vec4<f32>(0.0)) {
        return tangent;
    }
    return vec4<f32>(normalize(basis * tangent.xyz), tangent.w * select(-1.0, 1.0, determinant(basis) >= 0.0));
}

fn mesh_world(position: vec3<f32>, normal: vec3<f32>, smooth_normal: vec3<f32>, tangent: vec4<f32>, model: mat4x4<f32>, skin: SkinIn) -> MeshWorld {
    @if(skinned)
    let world = skin.weights.x * joint_matrices[skin.joints.x]
        + skin.weights.y * joint_matrices[skin.joints.y]
        + skin.weights.z * joint_matrices[skin.joints.z]
        + skin.weights.w * joint_matrices[skin.joints.w];
    @if(!skinned)
    let world = model;
    let basis = mat3x3<f32>(world[0].xyz, world[1].xyz, world[2].xyz);
    return MeshWorld(
        (world * vec4<f32>(position, 1.0)).xyz,
        world_normal(normal, basis),
        world_normal(smooth_normal, basis),
        world_tangent(tangent, basis),
    );
}
