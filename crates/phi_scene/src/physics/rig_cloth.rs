use super::RigClothPiece;

/// The cloth of a physics rig, on the model root, from its placement on. A despawn of the model
/// removes it.
#[derive(Debug, Clone, PartialEq)]
pub struct RigCloth {
    /// In the order of the `cloth` list of the rig.
    pub pieces: Vec<RigClothPiece>,
}
