use glam::Vec3;
use phi_scene::{ParticleInstance, ParticleQuadKind};

/// The world offsets of the corners (1, 0) and (0, 1) of a 3D particle that is not a
/// billboard, as `vs_main` in `particle.wesl`. A billboard, and a streak at rest, give `None`.
pub(crate) fn world_axes(
    quad: ParticleQuadKind,
    particle: &ParticleInstance,
    camera: Vec3,
    right: Vec3,
) -> Option<[Vec3; 2]> {
    let [x, y, z, size] = particle.position_size;
    match quad {
        ParticleQuadKind::Flat {
            x: flat_x,
            y: flat_y,
        } => {
            let (sin, cos) = particle.axis_rotation[3].sin_cos();
            let half = size * 0.5;
            Some([
                (flat_x * cos + flat_y * sin) * half,
                (flat_y * cos - flat_x * sin) * half,
            ])
        }
        ParticleQuadKind::Velocity => {
            let axis = stretch_axis(particle)?;
            // The streak turns around its axis to face the camera.
            let side = axis.normalize().cross(camera - Vec3::new(x, y, z));
            let side = if side.length_squared() > MIN_SQUARED_LENGTH {
                side.normalize()
            } else {
                right
            };
            Some(streak_axes(axis, size, side))
        }
        ParticleQuadKind::Billboard | ParticleQuadKind::Ribbon => None,
    }
}

/// The world offsets of the corners of a 2D streak in the screen plane. A particle at rest
/// gives `None`.
pub(crate) fn streak_axes_2d(particle: &ParticleInstance) -> Option<[Vec3; 2]> {
    let axis = stretch_axis(particle)?;
    let along = axis.normalize();
    let side = Vec3::new(along.y, -along.x, 0.0);
    Some(streak_axes(axis, particle.position_size[3], side))
}

/// The side and the stretch axis of a streak, with a length of `size + |axis|` along the axis.
fn streak_axes(axis: Vec3, size: f32, side: Vec3) -> [Vec3; 2] {
    [
        side * size * 0.5,
        axis.normalize() * (size + axis.length()) * 0.5,
    ]
}

/// The stretch axis, if it is long enough to normalize, with the threshold of `is_streak` in
/// `particle_look.wesl`.
fn stretch_axis(particle: &ParticleInstance) -> Option<Vec3> {
    let [x, y, z, _] = particle.axis_rotation;
    let axis = Vec3::new(x, y, z);
    (axis.length_squared() > MIN_SQUARED_LENGTH).then_some(axis)
}

/// The same value as `MIN_SQUARED_LENGTH` in `particle_look.wesl`.
const MIN_SQUARED_LENGTH: f32 = 1e-12;

#[cfg(test)]
mod tests {
    use super::*;

    /// A particle whose velocity decayed so far that the square of its stretch axis is 0 in
    /// f32, as after a high drag.
    fn decayed() -> ParticleInstance {
        ParticleInstance {
            position_size: [0.0, 0.0, 0.0, 0.5],
            axis_rotation: [1e-25, 0.0, 0.0, 0.0],
            ..ParticleInstance::default()
        }
    }

    #[test]
    fn a_decayed_3d_streak_draws_as_a_billboard() {
        let axes = world_axes(
            ParticleQuadKind::Velocity,
            &decayed(),
            Vec3::Z * 5.0,
            Vec3::X,
        );
        assert_eq!(axes, None);
    }

    #[test]
    fn a_decayed_2d_streak_draws_as_a_billboard() {
        assert_eq!(streak_axes_2d(&decayed()), None);
    }
}
