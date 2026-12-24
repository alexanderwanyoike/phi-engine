use phi_scene::LayerMask;

use crate::frustum::Frustum;

/// The frustum of one shadow atlas slot and the view layers that cast into it.
pub(crate) struct ShadowView {
    pub(crate) frustum: Frustum,
    pub(crate) casters: LayerMask,
}
