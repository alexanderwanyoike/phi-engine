use phi_core::Entity;

use super::ClothPieceFile;

/// One piece of the cloth of a placed rig.
#[derive(Debug, Clone, PartialEq)]
pub struct RigClothPiece {
    pub file: ClothPieceFile,
    /// The bone entities in the order of `file.bones`.
    pub bones: Vec<Entity>,
}

impl RigClothPiece {
    /// The number of bones in the pinned rows, which the animation keeps.
    pub fn pinned_bones(&self) -> usize {
        self.file.pinned_rows as usize * self.file.columns as usize
    }
}
