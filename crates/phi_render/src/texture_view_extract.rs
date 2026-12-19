use phi_core::{Entity, Vec3, World};
use phi_scene::{
    GlobalTransform2D, GlobalTransform3D, RenderTextures, TextureCamera2D, TextureCamera3D,
};

use crate::{
    Camera2DDesc, Camera3DDesc, RenderTextureDesc, SkippedView, TextureCameraKind, TextureView3D,
    ViewCamera, ViewClipPlane, ViewDesc, ViewSkip,
};

pub(crate) fn texture_views(
    world: &World,
    transform_2d: fn(&World, Entity) -> Option<GlobalTransform2D>,
    transform_3d: fn(&World, Entity) -> Option<GlobalTransform3D>,
) -> (Vec<ViewDesc>, Vec<SkippedView>) {
    let mut views = Vec::new();
    let mut skipped = Vec::new();
    let mut record = |entity, target, order, kind, result| match result {
        Ok(camera) => views.push(ViewDesc {
            entity,
            target,
            order,
            camera,
        }),
        Err(reason) => skipped.push(SkippedView {
            entity,
            target,
            order,
            kind,
            reason,
        }),
    };
    for (entity, camera) in world.query::<TextureCamera3D>() {
        let result = camera_3d(camera, || transform_3d(world, entity));
        record(
            entity,
            camera.target,
            camera.order,
            TextureCameraKind::ThreeD,
            result,
        );
    }
    for (entity, camera) in world.query::<TextureCamera2D>() {
        let result = camera_2d(camera, || transform_2d(world, entity));
        record(
            entity,
            camera.target,
            camera.order,
            TextureCameraKind::TwoD,
            result,
        );
    }
    views.sort_by_key(|view| (view.order, view.entity.to_u64()));
    (views, skipped)
}

fn camera_3d(
    camera: &TextureCamera3D,
    transform: impl FnOnce() -> Option<GlobalTransform3D>,
) -> Result<ViewCamera, ViewSkip> {
    if !camera.active {
        return Err(ViewSkip::Inactive);
    }
    camera.validate_projection()?;
    let GlobalTransform3D(affine) = transform().ok_or(ViewSkip::MissingTransform3D)?;
    let position = affine.translation.into();
    let axis = |v| {
        affine
            .transform_vector3(v)
            .try_normalize()
            .ok_or(ViewSkip::InvalidAxes)
    };
    let forward = axis(Vec3::NEG_Z)?;
    let up = axis(Vec3::Y)?;
    if forward.cross(up).length_squared() < f32::EPSILON {
        return Err(ViewSkip::InvalidAxes);
    }
    let description = Camera3DDesc {
        position,
        target: position + forward,
        up,
        fov_y_degrees: camera.fov_y_degrees,
        near: camera.near,
        far: camera.far,
        layer_mask: camera.layers,
    };
    let clip_plane = camera
        .clip_plane
        .map(|plane| ViewClipPlane::from_world(plane, &description))
        .transpose()?;
    Ok(ViewCamera::ThreeD(TextureView3D {
        camera: description,
        clear: camera.clear,
        clip_plane,
    }))
}

fn camera_2d(
    camera: &TextureCamera2D,
    transform: impl FnOnce() -> Option<GlobalTransform2D>,
) -> Result<ViewCamera, ViewSkip> {
    if !camera.active {
        return Err(ViewSkip::Inactive);
    }
    camera.validate_projection()?;
    let position = transform()
        .ok_or(ViewSkip::MissingTransform2D)?
        .affine
        .translation;
    Ok(ViewCamera::TwoD(Camera2DDesc {
        position,
        half_height: camera.half_height,
        clear: phi_scene::CameraClear::Color(camera.clear_color),
        layer_mask: camera.layers,
    }))
}

pub(crate) fn render_textures(world: &World) -> Vec<RenderTextureDesc> {
    world
        .get_resource::<RenderTextures>()
        .map_or_else(Vec::new, |textures| {
            textures
                .iter()
                .map(|(id, name, size)| RenderTextureDesc {
                    id,
                    name: name.to_owned(),
                    size,
                })
                .collect()
        })
}
