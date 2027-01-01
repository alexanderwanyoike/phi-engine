use phi_core::{Entity, Transform2D, Transform3D, World};
use phi_scene::{GlobalTransform2D, GlobalTransform3D};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WireTransform2D {
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub z: f32,
}

impl From<&Transform2D> for WireTransform2D {
    fn from(value: &Transform2D) -> Self {
        Self {
            x: value.position.x,
            y: value.position.y,
            rotation: value.rotation,
            scale_x: value.scale.x,
            scale_y: value.scale.y,
            z: value.z,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WireTransform3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rotation: [f32; 4],
    pub scale_x: f32,
    pub scale_y: f32,
    pub scale_z: f32,
}

impl From<&Transform3D> for WireTransform3D {
    fn from(value: &Transform3D) -> Self {
        Self {
            x: value.position.x,
            y: value.position.y,
            z: value.position.z,
            rotation: value.rotation.to_array(),
            scale_x: value.scale.x,
            scale_y: value.scale.y,
            scale_z: value.scale.z,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub(crate) struct WireTransforms {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) transform2d: Option<WireTransform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) transform3d: Option<WireTransform3D>,
}

#[derive(Clone, Copy)]
pub(crate) struct WorldPose {
    two: Option<GlobalTransform2D>,
    three: Option<GlobalTransform3D>,
}

impl WorldPose {
    pub(crate) fn capture(world: &World, entity: Entity) -> Self {
        // Removing a local transform can leave an old global component.
        Self {
            two: world
                .get_component::<Transform2D>(entity)
                .and_then(|_| world.get_component::<GlobalTransform2D>(entity))
                .copied(),
            three: world
                .get_component::<Transform3D>(entity)
                .and_then(|_| world.get_component::<GlobalTransform3D>(entity))
                .copied(),
        }
    }

    pub(crate) fn wire(&self) -> WireTransforms {
        WireTransforms {
            transform2d: self
                .two
                .and_then(GlobalTransform2D::to_transform)
                .as_ref()
                .map(Into::into),
            transform3d: self
                .three
                .and_then(GlobalTransform3D::to_transform)
                .as_ref()
                .map(Into::into),
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct WorldLink {
    pub(crate) id: i64,
    pub(crate) use_local: bool,
}

#[derive(Debug, Serialize)]
pub(crate) struct TransformUpdate {
    pub(crate) id: i64,
    #[serde(flatten)]
    pub(crate) transforms: WireTransforms,
}
