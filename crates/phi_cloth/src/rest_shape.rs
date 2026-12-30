use phi_core::{Entity, Mat4, Vec3, World};
use phi_scene::{ancestors, rest_transform, RigClothPiece};

use crate::free_bone_rest::FreeBoneRest;
use crate::grid_frame::grid_frame;

/// The rest shape of a piece: its anchor, the place of each bone in the space of the anchor in
/// the rest pose of the model, and the rest of each free bone. It does not depend on the clip at
/// the time of the placement.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RestShape {
    pub anchor: Entity,
    pub positions: Vec<Vec3>,
    /// Parents before children, so that the bones pass can use the new pose of a free parent.
    pub free: Vec<FreeBoneRest>,
}

impl RestShape {
    /// `None` if a script despawned a bone or an entity between a bone and the anchor.
    pub(crate) fn of(world: &World, piece: &RigClothPiece) -> Option<Self> {
        let anchor = anchor(world, &piece.bones)?;
        let positions: Vec<Vec3> = piece
            .bones
            .iter()
            .map(|&bone| rest_in(world, bone, anchor).map(|rest| rest.transform_point3(Vec3::ZERO)))
            .collect::<Option<_>>()?;
        let columns = piece.file.columns as usize;
        let mut free = piece.bones[piece.pinned_bones()..]
            .iter()
            .enumerate()
            .map(|(offset, &bone)| {
                let index = piece.pinned_bones() + offset;
                let parent = ancestors(world, bone).next()?;
                let parent_rest = rest_in(world, parent, anchor)?.inverse();
                let frame = grid_frame(index, columns, positions.len(), |other| {
                    parent_rest.transform_point3(positions[other])
                });
                let rotation = rest_transform(world, bone)?.rotation;
                let depth = ancestors(world, bone).count();
                Some((
                    depth,
                    FreeBoneRest {
                        index,
                        parent,
                        frame,
                        rotation,
                    },
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        free.sort_by_key(|&(depth, _)| depth);
        let free = free.into_iter().map(|(_, rest)| rest).collect();
        Some(Self {
            anchor,
            positions,
            free,
        })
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

/// The rest pose of `entity` in the space of `anchor`, from the rest pose of each entity between
/// them.
fn rest_in(world: &World, entity: Entity, anchor: Entity) -> Option<Mat4> {
    let mut matrix = Mat4::IDENTITY;
    for above in std::iter::once(entity).chain(ancestors(world, entity)) {
        if above == anchor {
            return Some(matrix);
        }
        matrix = rest_transform(world, above)?.matrix() * matrix;
    }
    None
}
