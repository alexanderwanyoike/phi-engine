use phi_core::{Entity, World};
use phi_scene::RigCloth;

use crate::piece_build::PieceBuild;
use crate::rest_shape::RestShape;
use crate::shape_source::ShapeSource;

/// The rest shape of each piece of a model, in the order of its `RigCloth`, and the build of each
/// entry. A rest shape is calculated one time for each piece, in the first `FixedUpdate` after the
/// placement or a new rig that changed its grid.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClothRest {
    /// In the order of the shapes.
    pub sources: Vec<ShapeSource>,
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
            sources: cloth.pieces.iter().map(ShapeSource::of).collect(),
            builds: vec![None; shapes.len()],
            shapes,
            last_build,
        })
    }

    /// Whether the rest shapes are those of the pieces of `cloth`, in their order.
    pub(crate) fn is_of(&self, cloth: &RigCloth) -> bool {
        self.sources.len() == cloth.pieces.len()
            && self
                .sources
                .iter()
                .zip(&cloth.pieces)
                .all(|(source, piece)| source.is_of(piece))
    }

    /// The rest shapes of the pieces of `cloth`. A piece with the source of an old piece keeps its
    /// shape and build. `None` if a script despawned a bone of a new piece.
    pub(crate) fn follow(&self, world: &World, cloth: &RigCloth) -> Option<Self> {
        let mut sources = Vec::new();
        let mut shapes = Vec::new();
        let mut builds = Vec::new();
        for piece in &cloth.pieces {
            let (shape, build) = match self.sources.iter().position(|old| old.is_of(piece)) {
                Some(old) => (self.shapes[old].clone(), self.builds[old]),
                None => (RestShape::of(world, piece)?, None),
            };
            sources.push(ShapeSource::of(piece));
            shapes.push(shape);
            builds.push(build);
        }
        Some(Self {
            sources,
            shapes,
            builds,
            last_build: self.last_build,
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
