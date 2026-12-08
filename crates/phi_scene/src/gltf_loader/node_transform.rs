use glam::{Mat3, Quat, Vec3, Vec4};
use gltf::scene::Transform;
use phi_core::Transform3D;

pub(super) fn read(transform: Transform) -> Result<Transform3D, &'static str> {
    let result = match transform {
        Transform::Decomposed {
            translation,
            rotation,
            scale,
        } => Transform3D {
            position: translation.into(),
            rotation: Quat::from_array(rotation),
            scale: scale.into(),
        },
        Transform::Matrix { matrix } => from_matrix(matrix)?,
    };
    if !result.position.is_finite() || !result.scale.is_finite() || !result.rotation.is_normalized()
    {
        return Err("invalid local transform");
    }
    Ok(result)
}

fn from_matrix(matrix: [[f32; 4]; 4]) -> Result<Transform3D, &'static str> {
    if [matrix[0][3], matrix[1][3], matrix[2][3], matrix[3][3]] != [0.0, 0.0, 0.0, 1.0] {
        return Err("the matrix is not affine");
    }
    let mut axes = [
        Vec4::from_array(matrix[0]).truncate(),
        Vec4::from_array(matrix[1]).truncate(),
        Vec4::from_array(matrix[2]).truncate(),
    ];
    let mut scale = Vec3::ZERO;
    let mut present = Vec::new();
    for (index, axis) in axes.iter_mut().enumerate() {
        // Squaring a finite f32 column can overflow or underflow before its length is known.
        let wide = axis.as_dvec3();
        let length = wide.length();
        scale[index] = length as f32;
        if length != 0.0 {
            *axis = (wide / length).as_vec3();
            present.push(index);
        }
    }
    if !scale.is_finite() || axes.iter().any(|axis| !axis.is_finite()) {
        return Err("invalid matrix scale");
    }
    for (i, &axis) in present.iter().enumerate() {
        for &other in &present[i + 1..] {
            if axes[axis].dot(axes[other]).abs() > 1e-5 {
                return Err("the matrix contains shear");
            }
        }
    }
    // A zero scale axis does not specify a direction. Complete a right-handed
    // orthonormal basis to preserve every nonzero column of the original matrix.
    match present.as_slice() {
        [0, 1, 2] => {
            if axes[0].cross(axes[1]).dot(axes[2]) < 0.0 {
                axes[2] = -axes[2];
                scale.z = -scale.z;
            }
        }
        [first, second] => {
            let missing = 3 - first - second;
            axes[missing] = axes[(missing + 1) % 3]
                .cross(axes[(missing + 2) % 3])
                .normalize();
        }
        [index] => {
            let next = (index + 1) % 3;
            axes[next] = axes[*index].any_orthonormal_vector();
            axes[(index + 2) % 3] = axes[*index].cross(axes[next]).normalize();
        }
        [] => axes = [Vec3::X, Vec3::Y, Vec3::Z],
        _ => unreachable!("there are only three axes"),
    }
    Ok(Transform3D {
        position: Vec4::from_array(matrix[3]).truncate(),
        rotation: Quat::from_mat3(&Mat3::from_cols(axes[0], axes[1], axes[2])).normalize(),
        scale,
    })
}
