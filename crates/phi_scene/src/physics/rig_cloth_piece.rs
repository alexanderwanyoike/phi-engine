use phi_core::{Entity, World};

use crate::{ClipPose, InterpolatedPose3D};

use super::{ClothPatch, ClothPieceFile};

/// One piece of the cloth of a placed rig, with its live state.
#[derive(Debug, Clone, PartialEq)]
pub struct RigClothPiece {
    pub file: ClothPieceFile,
    /// The bone entities in the order of `file.bones`.
    pub bones: Vec<Entity>,
    pub enabled: bool,
    /// The values of `SetCloth` over the file values.
    pub patch: ClothPatch,
    /// `SetCloth` raises it for a change of the values, which keeps the particles.
    pub tune: u64,
    /// `SetCloth` raises it when `enabled` goes from `false` to `true`, which starts the piece
    /// again from its rest shape.
    pub restart: u64,
}

impl RigClothPiece {
    /// An enabled piece with the file values.
    pub fn new(file: ClothPieceFile, bones: Vec<Entity>) -> Self {
        Self {
            file,
            bones,
            enabled: true,
            patch: ClothPatch::default(),
            tune: 0,
            restart: 0,
        }
    }

    /// The number of bones in the pinned rows, which the animation keeps.
    pub fn pinned_bones(&self) -> usize {
        self.file.pinned_rows as usize * self.file.columns as usize
    }

    /// The file values with the values of `SetCloth`.
    pub fn values(&self) -> ClothPieceFile {
        self.patch.apply(&self.file)
    }

    /// Puts each free bone at its clip pose of this step, and the animation owns it again.
    pub fn give_free_bones_to_clip(&self, world: &mut World) {
        for &bone in &self.bones[self.pinned_bones()..] {
            if let Some(&ClipPose(pose)) = world.get_component::<ClipPose>(bone) {
                world.insert_component(bone, pose);
            }
            world.remove_component::<ClipPose>(bone);
            world.remove_component::<InterpolatedPose3D>(bone);
        }
    }
}
