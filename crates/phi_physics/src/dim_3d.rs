//! The parts of the physics that differ between 2D and 3D, for 3D.

pub(crate) mod compound_transforms;
pub(crate) mod parent_space;
pub(crate) mod rapier_math;
pub(crate) mod shapes;

pub(crate) use rapier3d as rapier;
