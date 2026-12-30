use phi_core::{Entity, World};

use crate::{ClipPose, PhysicsRigFile, RigCloth, RigClothPiece};

/// The live state of the old cloth of a model while a new rig replaces it (HLDD 8.2). A piece
/// that the new rig does not change stays as it is. A piece that it changes keeps its name and
/// `enabled`, and restarts with the new values.
pub(crate) struct KeptCloth {
    old: Vec<RigClothPiece>,
    /// The clip poses of the free bones of the pieces that do not change, because the placement of
    /// the new rig gives each free bone a clip pose at rest.
    clip_poses: Vec<(Entity, Option<ClipPose>)>,
}

impl KeptCloth {
    /// Takes the old cloth of `model`. The free bones of each piece that `new` changes or removes
    /// go back to their clip at once, as the bones of the old parts do.
    pub(crate) fn take(world: &mut World, model: Entity, new: &PhysicsRigFile) -> Option<Self> {
        let old = world.remove_component::<RigCloth>(model)?.pieces;
        let mut clip_poses = Vec::new();
        for piece in &old {
            if new.cloth.contains(&piece.file) {
                clip_poses.extend(
                    piece.bones[piece.pinned_bones()..]
                        .iter()
                        .map(|&bone| (bone, world.get_component::<ClipPose>(bone).copied())),
                );
            } else {
                piece.give_free_bones_to_clip(world);
            }
        }
        Some(Self { old, clip_poses })
    }

    /// Gives the new cloth of `model` the state of the old pieces with the same names.
    pub(crate) fn give(self, world: &mut World, model: Entity) {
        let Some(cloth) = world.get_component_mut::<RigCloth>(model) else {
            return;
        };
        for piece in &mut cloth.pieces {
            let Some(old) = self.old.iter().find(|old| old.file.name == piece.file.name) else {
                continue;
            };
            if old.file == piece.file {
                piece.clone_from(old);
            } else {
                piece.enabled = old.enabled;
                piece.tune = old.tune;
                piece.restart = old.restart + 1;
            }
        }
        for (bone, pose) in self.clip_poses {
            if let Some(pose) = pose {
                world.insert_component(bone, pose);
            } else {
                world.remove_component::<ClipPose>(bone);
            }
        }
    }
}
