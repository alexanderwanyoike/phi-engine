use phi_core::Vec2;
use thiserror::Error;

use super::dimension::DimensionParts;
use super::{
    visit_with_body_above, BodiesAbove, ColliderShape2D, ColliderShape3D, CollisionLayerNames,
    NodeParts,
};
use crate::scene_nodes::visit_scene_entities;
use crate::{EntityNode, SceneNode};

/// A physics field that the scene cannot use. The error includes its JSON path.
#[derive(Debug, Error)]
#[error("{entity_path}.{field}: {message}")]
pub struct ScenePhysicsError {
    entity_path: String,
    field: String,
    message: String,
}

impl ScenePhysicsError {
    pub(crate) fn new(
        entity_path: &str,
        field: impl std::fmt::Display,
        message: impl Into<String>,
    ) -> Self {
        Self {
            entity_path: entity_path.to_owned(),
            field: field.to_string(),
            message: message.into(),
        }
    }

    pub(crate) fn at_entity(mut self, id: u64) -> Self {
        self.entity_path = format!("entity {id}");
        self
    }
}

pub(crate) fn validate_physics_fields(entities: &[SceneNode]) -> Result<(), ScenePhysicsError> {
    visit_scene_entities(entities, "entities", |entity, path| {
        validate_physics_entity(entity, path)?;
        validate_joint_fields(&NodeParts::new(entity), path)
    })?;
    visit_with_body_above(entities, |node, path, above| match node.as_entity() {
        Some(entity) => above.check(&NodeParts::new(entity), path),
        None => Ok(()),
    })
}

/// Checks one entity of a scene file as the loader does, with the bodies above it in the file.
pub(crate) fn check_scene_entity(
    entity: &EntityNode,
    path: &str,
    above: &BodiesAbove,
) -> Result<(), ScenePhysicsError> {
    validate_physics_entity(entity, path)?;
    let parts = NodeParts::new(entity);
    validate_joint_fields(&parts, path)?;
    above.check(&parts, path)
}

pub(crate) fn validate_physics_entity(
    entity: &EntityNode,
    path: &str,
) -> Result<(), ScenePhysicsError> {
    if entity.bone_attachment.is_some() {
        validate_attachment_body(path, entity.body.is_some(), entity.character_body.is_some())?;
    }
    if entity.collider2d.is_some() && entity.collider3d.is_some() {
        return Err(ScenePhysicsError::new(
            path,
            "collider3d",
            "an entity cannot have both a 2D collider and a 3D collider",
        ));
    }
    if let Some(body) = entity.body {
        check_nonnegative_fields(
            path,
            "body",
            &[
                ("linear_damping", body.linear_damping),
                ("angular_damping", body.angular_damping),
            ],
        )?;
        check_finite(path, "body.gravity_scale", body.gravity_scale)?;
    }
    if let Some(character) = entity.character_body {
        if entity.body.is_some() {
            return Err(ScenePhysicsError::new(
                path,
                "character_body",
                "a character body cannot share an entity with a body",
            ));
        }
        if entity.collider2d.is_none() && entity.collider3d.is_none() {
            return Err(ScenePhysicsError::new(
                path,
                "character_body",
                "a character body needs a collider",
            ));
        }
        character.validate().map_err(|error| {
            ScenePhysicsError::new(
                path,
                format!("character_body.{}", error.field()),
                error.to_string(),
            )
        })?;
    }

    validate_physics_dimensions(&NodeParts::new(entity), path)?;
    if let Some(collider) = &entity.collider2d {
        check_nonnegative_fields(
            path,
            "collider2d",
            &[
                ("friction", collider.friction),
                ("restitution", collider.restitution),
                ("density", collider.density),
            ],
        )?;
        check_offset(path, "collider2d", collider.offset.to_array())?;
        validate_collider_shape_2d(path, &collider.shape)?;
    }
    if let Some(collider) = &entity.collider3d {
        check_nonnegative_fields(
            path,
            "collider3d",
            &[
                ("friction", collider.friction),
                ("restitution", collider.restitution),
                ("density", collider.density),
            ],
        )?;
        check_offset(path, "collider3d", collider.offset.to_array())?;
        validate_collider_shape_3d(path, &collider.shape)?;
    }
    Ok(())
}

pub(crate) fn validate_attachment_body(
    path: &str,
    body: bool,
    character_body: bool,
) -> Result<(), ScenePhysicsError> {
    for (field, present) in [("body", body), ("character_body", character_body)] {
        if present {
            return Err(ScenePhysicsError::new(
                path,
                field,
                "a bone attachment cannot have a physics body",
            ));
        }
    }
    Ok(())
}

pub(crate) fn validate_physics_dimensions(
    node: &NodeParts<'_>,
    path: &str,
) -> Result<(), ScenePhysicsError> {
    let entity = node.entity;
    let has_2d = node.has_transform_2d();
    let has_3d = node.has_transform_3d();
    if entity.bone_attachment.is_some() && has_2d {
        return Err(ScenePhysicsError::new(
            path,
            "transform2d",
            "a bone attachment needs a 3D transform, not a 2D transform",
        ));
    }
    if entity.collider2d.is_some() && has_3d && !has_2d {
        return Err(ScenePhysicsError::new(
            path,
            "collider2d",
            "a 3D entity cannot use a 2D collider",
        ));
    }
    if entity.collider3d.is_some() && has_2d && !has_3d {
        return Err(ScenePhysicsError::new(
            path,
            "collider3d",
            "a 2D entity cannot use a 3D collider",
        ));
    }
    Ok(())
}

/// Checks the joint of an entity without the body above it.
pub(crate) fn validate_joint_fields(
    node: &NodeParts<'_>,
    path: &str,
) -> Result<(), ScenePhysicsError> {
    let Some(joint) = &node.entity.joint else {
        return Ok(());
    };
    let refuse = |message| Err(ScenePhysicsError::new(path, "joint", message));
    if !node.has_body() {
        return refuse("a joint needs a body on the same entity");
    }
    let Some(dimension) = node.dimension() else {
        return refuse(
            "a joint needs a body in 2D or 3D physics. Give the entity a transform2d or a \
             transform3d",
        );
    };
    joint.check(dimension).map_err(|error| {
        ScenePhysicsError::new(path, format!("joint.{}", error.field), error.message)
    })
}

fn check_nonnegative_fields(
    path: &str,
    component: &str,
    fields: &[(&str, f32)],
) -> Result<(), ScenePhysicsError> {
    for &(field, value) in fields {
        if !value.is_finite() || value < 0.0 {
            return Err(ScenePhysicsError::new(
                path,
                format_args!("{component}.{field}"),
                "the value must be finite and at least zero",
            ));
        }
    }
    Ok(())
}

fn check_finite(
    path: &str,
    field: impl std::fmt::Display,
    value: f32,
) -> Result<(), ScenePhysicsError> {
    if !value.is_finite() {
        return Err(ScenePhysicsError::new(
            path,
            field,
            "the value must be finite",
        ));
    }
    Ok(())
}

fn check_offset<const N: usize>(
    path: &str,
    component: &str,
    offset: [f32; N],
) -> Result<(), ScenePhysicsError> {
    for (axis, value) in offset.into_iter().enumerate() {
        check_finite(path, format_args!("{component}.offset[{axis}]"), value)?;
    }
    Ok(())
}

pub fn validate_collider_shape_2d(
    path: &str,
    shape: &ColliderShape2D,
) -> Result<(), ScenePhysicsError> {
    match shape {
        ColliderShape2D::Rectangle { half_extents } => {
            check_extents(path, "collider2d.shape.rectangle", half_extents.to_array())
        }
        ColliderShape2D::Circle { radius } => {
            check_size(path, "collider2d.shape.circle.radius", *radius)
        }
        ColliderShape2D::Capsule { radius, height } => {
            check_capsule(path, "collider2d.shape.capsule", *radius, *height)
        }
        ColliderShape2D::Polygon { points } => {
            if is_convex_polygon(points) {
                Ok(())
            } else {
                Err(ScenePhysicsError::new(
                    path,
                    "collider2d.shape.polygon.points",
                    "the points must form a convex polygon with positive area",
                ))
            }
        }
    }
}

pub fn validate_collider_shape_3d(
    path: &str,
    shape: &ColliderShape3D,
) -> Result<(), ScenePhysicsError> {
    validate_shape_3d(path, "collider3d.shape", shape)
}

/// Checks a 3D shape at the field `field` of the entity at `path`.
pub(crate) fn validate_shape_3d(
    path: &str,
    field: &str,
    shape: &ColliderShape3D,
) -> Result<(), ScenePhysicsError> {
    match shape {
        ColliderShape3D::Box { half_extents } => {
            check_extents(path, &format!("{field}.box"), half_extents.to_array())
        }
        ColliderShape3D::Sphere { radius } => {
            check_size(path, format_args!("{field}.sphere.radius"), *radius)
        }
        ColliderShape3D::Capsule { radius, height } => {
            check_capsule(path, &format!("{field}.capsule"), *radius, *height)
        }
        ColliderShape3D::Cylinder { radius, height } => {
            check_size(path, format_args!("{field}.cylinder.radius"), *radius)?;
            check_size(path, format_args!("{field}.cylinder.height"), *height)
        }
    }
}

fn check_capsule(
    path: &str,
    shape: &str,
    radius: f32,
    height: f32,
) -> Result<(), ScenePhysicsError> {
    check_size(path, format_args!("{shape}.radius"), radius)?;
    check_size(path, format_args!("{shape}.height"), height)?;
    if f64::from(height) < 2.0 * f64::from(radius) {
        return Err(ScenePhysicsError::new(
            path,
            format_args!("{shape}.height"),
            "the capsule height must be at least twice its radius",
        ));
    }
    Ok(())
}

fn check_extents<const N: usize>(
    path: &str,
    shape: &str,
    extents: [f32; N],
) -> Result<(), ScenePhysicsError> {
    for (axis, extent) in extents.into_iter().enumerate() {
        check_size(path, format_args!("{shape}.half_extents[{axis}]"), extent)?;
    }
    Ok(())
}

fn check_size(
    path: &str,
    field: impl std::fmt::Display,
    value: f32,
) -> Result<(), ScenePhysicsError> {
    if value.is_finite() && value > 0.0 {
        return Ok(());
    }
    Err(ScenePhysicsError::new(
        path,
        field,
        "the size must be positive and finite",
    ))
}

fn is_convex_polygon(points: &[Vec2]) -> bool {
    if points.len() < 3 {
        return false;
    }

    let mut on_left = false;
    let mut on_right = false;
    // Each edge must have every other vertex on the same side. This also rejects crossed edges.
    for (index, &start) in points.iter().enumerate() {
        if !start.is_finite() || points[..index].contains(&start) {
            return false;
        }
        let start = start.as_dvec2();
        let edge = points[(index + 1) % points.len()].as_dvec2() - start;
        for point in points {
            let side = edge.perp_dot(point.as_dvec2() - start);
            on_left |= side > 0.0;
            on_right |= side < 0.0;
        }
        if on_left && on_right {
            return false;
        }
    }
    on_left || on_right
}

pub(crate) fn validate_collision_layers(
    entities: &[SceneNode],
    layers: &CollisionLayerNames,
) -> Result<(), ScenePhysicsError> {
    visit_scene_entities(entities, "entities", |entity, path| {
        validate_entity_layers(entity, path, layers)
    })
}

pub(crate) fn validate_entity_layers(
    entity: &EntityNode,
    path: &str,
    layers: &CollisionLayerNames,
) -> Result<(), ScenePhysicsError> {
    if let Some(collider) = &entity.collider2d {
        check_layers(path, "collider2d.layers", &collider.layers, layers)?;
        if let Some(mask) = &collider.mask {
            check_layers(path, "collider2d.mask", mask, layers)?;
        }
    }
    if let Some(collider) = &entity.collider3d {
        check_layers(path, "collider3d.layers", &collider.layers, layers)?;
        if let Some(mask) = &collider.mask {
            check_layers(path, "collider3d.mask", mask, layers)?;
        }
    }
    Ok(())
}

/// Checks the layer names at the list field `field`, such as `collider3d.mask`.
pub(super) fn check_layers(
    path: &str,
    field: &str,
    names: &[String],
    layers: &CollisionLayerNames,
) -> Result<(), ScenePhysicsError> {
    for (position, name) in names.iter().enumerate() {
        if layers.bit(name).is_none() {
            return Err(ScenePhysicsError::new(
                path,
                format_args!("{field}[{position}]"),
                format!("unknown collision layer {name:?}"),
            ));
        }
    }
    Ok(())
}
