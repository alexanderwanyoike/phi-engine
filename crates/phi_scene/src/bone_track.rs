use phi_core::{Quat, Vec3};

use crate::Keyframes;

/// The translation, rotation and scale channels for one name path.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoneTrack {
    pub path: String,
    pub translation: Option<Keyframes<Vec3>>,
    pub rotation: Option<Keyframes<Quat>>,
    pub scale: Option<Keyframes<Vec3>>,
}
