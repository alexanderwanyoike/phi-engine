use phi_core::Vec2;
use phi_scene::ColliderShape2D;
use rapier2d::geometry::SharedShape;

use super::rapier_math::vector;

/// `None` for a polygon that the scale leaves no area, or so little that it is a line.
pub(crate) fn shape(shape: &ColliderShape2D, scale: Vec2) -> Option<SharedShape> {
    let size = scale.abs();
    match *shape {
        ColliderShape2D::Rectangle { half_extents } => {
            let half = half_extents * size;
            Some(SharedShape::cuboid(half.x, half.y))
        }
        ColliderShape2D::Circle { radius } => Some(SharedShape::ball(radius * size.max_element())),
        ColliderShape2D::Capsule { radius, height } => {
            let radius = radius * size.x;
            Some(SharedShape::capsule_y(
                (height * size.y * 0.5 - radius).max(0.0),
                radius,
            ))
        }
        ColliderShape2D::Polygon { ref points } => {
            polygon(points.iter().map(|&point| point * scale).collect())
        }
    }
}

/// Rapier needs the points against the clock. A mirror turns the order around, so the order comes
/// from the area of the scaled points. Rapier does not refuse a polygon with no area.
fn polygon(mut points: Vec<Vec2>) -> Option<SharedShape> {
    let area = signed_area(&points);
    if !area.is_normal() {
        return None;
    }
    if area < 0.0 {
        points.reverse();
    }
    let corners = corners(&points).into_iter().map(vector).collect();
    // `convex_polyline` can remove all points of a very round polygon.
    SharedShape::convex_polyline_unmodified(corners)
}

/// Rapier stands a body on one edge. So a point on a straight edge would leave the body without
/// support on one side of the point, and the body would tip over. Each edge starts at the last
/// corner, so the small turns of a round polygon add up and it keeps enough points.
fn corners(points: &[Vec2]) -> Vec<Vec2> {
    let mut corners: Vec<Vec2> = Vec::with_capacity(points.len());
    for (index, &point) in points.iter().enumerate() {
        let next = points[(index + 1) % points.len()];
        if corners
            .last()
            .is_none_or(|&last| is_corner(last, point, next))
        {
            corners.push(point);
        }
    }
    // The loop had no edge before the first point.
    if let [first, second, .., last] = corners[..] {
        if !is_corner(last, first, second) {
            corners.remove(0);
        }
    }
    corners
}

/// A turn of less than about 0.001 radians is no corner. Rapier compares the normals of the edges
/// in f32, which cannot separate two normals that are nearer than about 0.0005 radians.
fn is_corner(before: Vec2, point: Vec2, after: Vec2) -> bool {
    const STRAIGHT: f32 = 1e-3;
    let (edge, next_edge) = (point - before, after - point);
    edge.perp_dot(next_edge) > STRAIGHT * edge.dot(next_edge)
}

/// Positive if the order of the points is against the clock.
fn signed_area(points: &[Vec2]) -> f32 {
    let Some(&origin) = points.first() else {
        return 0.0;
    };
    let doubled: f32 = points
        .windows(2)
        .map(|edge| (edge[0] - origin).perp_dot(edge[1] - origin))
        .sum();
    doubled * 0.5
}
