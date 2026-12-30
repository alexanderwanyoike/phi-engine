use super::ClothBodyPiece;

/// The pieces of cloth of a model that the 3D physics step simulates, on the model root. A piece
/// that is off is not in the list. This component is all that the physics sees of cloth.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClothBody {
    pub pieces: Vec<ClothBodyPiece>,
}
