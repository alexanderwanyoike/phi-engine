use phi_core::Quat;
use phi_scene::Environment;

/// The turn of the sky about world Y in radians. A turn that is not finite is no turn.
pub(crate) fn sky_turn(environment: &Environment) -> f32 {
    if environment.sky_turn.is_finite() {
        environment.sky_turn
    } else {
        0.0
    }
}

/// The rotation from world space into the space of the sky.
pub(crate) fn world_to_sky(environment: &Environment) -> Quat {
    Quat::from_rotation_y(-sky_turn(environment))
}

/// The sine and the cosine of the turn, for `sky_turn` in the scene uniform.
pub(crate) fn turn_uniform(environment: &Environment) -> [f32; 4] {
    let (sin, cos) = sky_turn(environment).sin_cos();
    [sin, cos, 0.0, 0.0]
}
