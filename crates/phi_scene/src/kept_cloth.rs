use phi_core::{Entity, World};

use crate::{ClipPose, PhysicsRig, PhysicsRigFile, RigCloth, RigClothPiece};

/// The live state of the old cloth of a model while a new rig replaces it (HLDD 8.2). A piece
/// that the new rig does not change keeps its live state and takes its new file. A piece that it
/// changes keeps its name and `enabled`, and restarts with the new values.
pub(crate) struct KeptCloth {
    /// Each old piece, and whether the new rig keeps it as it is.
    old: Vec<(RigClothPiece, bool)>,
    /// The clip poses of the free bones of the pieces that do not change, because the placement of
    /// the new rig gives each free bone a clip pose at rest.
    clip_poses: Vec<(Entity, Option<ClipPose>)>,
}

impl KeptCloth {
    /// Takes the old cloth of `model`. The free bones of each piece that `new` changes or removes
    /// go back to their clip at once, as the bones of the old parts do.
    pub(crate) fn take(world: &mut World, model: Entity, new: &PhysicsRigFile) -> Option<Self> {
        let old_rig = world.get_component::<PhysicsRig>(model)?.file.clone();
        let old = world.remove_component::<RigCloth>(model)?.pieces;
        let mut clip_poses = Vec::new();
        let mut kept = Vec::new();
        for piece in old {
            // A piece with no layers or mask of its own has those of the rig in the physics.
            let file = piece.file.in_rig(&old_rig);
            let stays = new
                .cloth
                .iter()
                .any(|new_file| new_file.in_rig(new) == file);
            if stays {
                clip_poses.extend(
                    piece.bones[piece.pinned_bones()..]
                        .iter()
                        .map(|&bone| (bone, world.get_component::<ClipPose>(bone).copied())),
                );
            } else {
                piece.give_free_bones_to_clip(world);
            }
            kept.push((piece, stays));
        }
        Some(Self {
            old: kept,
            clip_poses,
        })
    }

    /// Gives the new cloth of `model` the state of the old pieces with the same names.
    pub(crate) fn give(self, world: &mut World, model: Entity) {
        let Some(cloth) = world.get_component_mut::<RigCloth>(model) else {
            return;
        };
        let mut off = Vec::new();
        for piece in &mut cloth.pieces {
            let Some((old, stays)) = self
                .old
                .iter()
                .find(|(old, _)| old.file.name == piece.file.name)
            else {
                continue;
            };
            if *stays {
                // The own layers and mask of the new file can differ when the values in the rig
                // are equal.
                let file = piece.file.clone();
                piece.clone_from(old);
                piece.file = file;
            } else {
                piece.enabled = old.enabled;
                piece.tune = old.tune;
                piece.restart = old.restart + 1;
                if !piece.enabled {
                    off.extend_from_slice(&piece.bones[piece.pinned_bones()..]);
                }
            }
        }
        // The placement gives each free bone a clip pose, and the clip owns the bones of a piece
        // that is off.
        for bone in off {
            world.remove_component::<ClipPose>(bone);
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
