use phi_core::{Entity, Mat4, Vec3, World};
use phi_scene::{ancestors, rest_transform, RigClothPiece};

/// The rest shape of a piece: its anchor, and the place of each bone in the space of the anchor in
/// the rest pose of the model. It does not depend on the clip at the time of the placement.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RestShape {
    pub anchor: Entity,
    pub positions: Vec<Vec3>,
}

impl RestShape {
    /// `None` if a script despawned a bone or an entity between a bone and the anchor.
    pub(crate) fn of(world: &World, piece: &RigClothPiece) -> Option<Self> {
        let anchor = anchor(world, &piece.bones)?;
        let positions = piece
            .bones
            .iter()
            .map(|&bone| place_in(world, bone, anchor))
            .collect::<Option<_>>()?;
        Some(Self { anchor, positions })
    }
}

/// The nearest entity above all bones.
fn anchor(world: &World, bones: &[Entity]) -> Option<Entity> {
    let (first, others) = bones.split_first()?;
    ancestors(world, *first).find(|&above| {
        others
            .iter()
            .all(|&bone| ancestors(world, bone).any(|other| other == above))
    })
}

/// The place of `bone` in the space of `anchor`, from the rest pose of each entity between them.
fn place_in(world: &World, bone: Entity, anchor: Entity) -> Option<Vec3> {
    let mut matrix = Mat4::IDENTITY;
    for entity in std::iter::once(bone).chain(ancestors(world, bone)) {
        if entity == anchor {
            return Some(matrix.transform_point3(Vec3::ZERO));
        }
        matrix = rest_transform(world, entity)?.matrix() * matrix;
    }
    None
}
