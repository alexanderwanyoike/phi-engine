use phi_core::Entity;
use phi_scene::RigClothPiece;

/// The fields of a piece that its rest shape and the name of its entry come from. A new rig that
/// keeps them keeps the rest shape of the piece.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShapeSource {
    pub name: String,
    pub bones: Vec<Entity>,
    pub columns: u32,
    pub pinned_rows: u32,
}

impl ShapeSource {
    pub(crate) fn of(piece: &RigClothPiece) -> Self {
        Self {
            name: piece.file.name.clone(),
            bones: piece.bones.clone(),
            columns: piece.file.columns,
            pinned_rows: piece.file.pinned_rows,
        }
    }

    pub(crate) fn is_of(&self, piece: &RigClothPiece) -> bool {
        self.name == piece.file.name
            && self.bones == piece.bones
            && self.columns == piece.file.columns
            && self.pinned_rows == piece.file.pinned_rows
    }
}
