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
    pub(crate) fn of(world: &World, piece: &RigClothPiece) -> Self {
        let anchor = anchor(world, &piece.bones);
        let positions = piece
            .bones
            .iter()
            .map(|&bone| place_in(world, bone, anchor))
            .collect();
        Self { anchor, positions }
    }
}

/// The nearest entity above all bones.
fn anchor(world: &World, bones: &[Entity]) -> Entity {
    let (first, others) = bones
        .split_first()
        .expect("a piece has 2 or more rows of bones");
    ancestors(world, *first)
        .find(|&above| {
            others
                .iter()
                .all(|&bone| ancestors(world, bone).any(|other| other == above))
        })
        .expect("the bones of a piece are below their model root")
}

/// The place of `bone` in the space of `anchor`, from the rest pose of each entity between them.
fn place_in(world: &World, bone: Entity, anchor: Entity) -> Vec3 {
    let mut matrix = Mat4::IDENTITY;
    for entity in std::iter::once(bone).chain(ancestors(world, bone)) {
        if entity == anchor {
            break;
        }
        let rest = rest_transform(world, entity).expect("a bone of a placed model has a pose");
        matrix = rest.matrix() * matrix;
    }
    matrix.transform_point3(Vec3::ZERO)
}
