use phi_core::{normalized_rotation, Quat, Transform3D, Vec3, Vec4};

use crate::SamplingError;

#[derive(Default)]
pub(crate) struct PoseBlend {
    position: Vec3,
    scale: Vec3,
    rotation: Vec4,
    first_rotation: Option<Quat>,
}

impl PoseBlend {
    pub(crate) fn add(&mut self, pose: Transform3D, weight: f32) {
        self.position += pose.position * weight;
        self.scale += pose.scale * weight;
        // Place equivalent quaternion signs in the same hemisphere before accumulating.
        let first = *self.first_rotation.get_or_insert(pose.rotation);
        let sign = if first.dot(pose.rotation) < 0.0 {
            -1.0
        } else {
            1.0
        };
        self.rotation += Vec4::from_array(pose.rotation.to_array()) * (sign * weight);
    }

    pub(crate) fn finish(self) -> Result<Transform3D, SamplingError> {
        if !self.position.is_finite() || !self.scale.is_finite() {
            return Err(SamplingError::NonfiniteVector);
        }
        let rotation = normalized_rotation(Quat::from_vec4(self.rotation))
            .ok_or(SamplingError::InvalidRotation)?;
        Ok(Transform3D {
            position: self.position,
            scale: self.scale,
            rotation,
        })
    }
}
