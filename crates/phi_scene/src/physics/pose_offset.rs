use phi_core::{Quat, Vec3};

/// The difference of a powered part to its clip pose, from a start of a limp or blending part. It
/// fades to nothing, so the part comes to its clip without a snap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoseOffset {
    /// The position of the part in the clip pose of the part.
    pub position: Vec3,
    /// The rotation of the part in the clip pose of the part.
    pub rotation: Quat,
    /// The seconds since the start, in fixed steps.
    pub elapsed: f32,
}

impl PoseOffset {
    /// Long enough for no snap, and short, so that a part that a hit bent in a blend comes back
    /// to its clip.
    pub const FADE: f32 = 0.3;

    /// The difference that makes `clip` into `now`.
    pub fn between(clip: (Vec3, Quat), now: (Vec3, Quat)) -> Self {
        let inverse = clip.1.inverse();
        Self {
            position: inverse * (now.0 - clip.0),
            rotation: inverse * now.1,
            elapsed: 0.0,
        }
    }

    /// The pose of the part with the faded difference to `clip`.
    pub fn apply(&self, clip: (Vec3, Quat)) -> (Vec3, Quat) {
        let weight = 1.0 - self.elapsed / Self::FADE;
        let position = self.position * weight;
        let rotation = Quat::IDENTITY.slerp(self.rotation, weight);
        (clip.0 + clip.1 * position, clip.1 * rotation)
    }

    /// The difference one fixed step later, or `None` after the fade.
    #[must_use]
    pub fn after(self, dt: f32) -> Option<Self> {
        let elapsed = self.elapsed + dt;
        (elapsed < Self::FADE).then_some(Self { elapsed, ..self })
    }
}
