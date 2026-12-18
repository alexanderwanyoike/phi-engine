use std::cmp::Ordering;

use phi_core::Entity;

/// The 2D draw order of sprites and particle draws, by `z`, then by entity.
pub fn draw_order_2d((a_z, a): (f32, Entity), (b_z, b): (f32, Entity)) -> Ordering {
    a_z.partial_cmp(&b_z)
        .unwrap_or_else(|| a_z.total_cmp(&b_z))
        .then_with(|| a.to_u64().cmp(&b.to_u64()))
}
