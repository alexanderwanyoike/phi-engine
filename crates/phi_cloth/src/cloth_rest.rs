use phi_core::{Entity, World};
use phi_scene::RigCloth;

use crate::piece_build::PieceBuild;
use crate::rest_shape::RestShape;

/// The rest shape of each piece of a model, in the order of its `RigCloth`, and the build of each
/// entry. The rest shapes are calculated one time for each `RigCloth`, in the first `FixedUpdate`
/// after the placement or a new rig.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClothRest {
    pub shapes: Vec<RestShape>,
    /// In the order of the shapes. `None` for a piece with no entry.
    pub builds: Vec<Option<PieceBuild>>,
    /// The last build number of the model. A new rig keeps the same model and piece names, so the
    /// physics sees a new soft body only from a new number.
    pub last_build: u64,
}

impl ClothRest {
    /// `None` if a script despawned a bone of the cloth.
    pub(crate) fn of(world: &World, model: Entity, last_build: u64) -> Option<Self> {
        let cloth = world.get_component::<RigCloth>(model)?;
        let shapes: Vec<RestShape> = cloth
            .pieces
            .iter()
            .map(|piece| RestShape::of(world, piece))
            .collect::<Option<_>>()?;
        Some(Self {
            builds: vec![None; shapes.len()],
            shapes,
            last_build,
        })
    }

    pub(crate) fn next_build(&mut self) -> u64 {
        self.last_build += 1;
        self.last_build
    }

    /// The place of the entry of the piece `index` in `ClothBody`, which has the order of the
    /// pieces.
    pub(crate) fn entry_index(&self, index: usize) -> usize {
        self.builds[..index].iter().flatten().count()
    }
}
