use phi_core::{Entity, Vec3, World};
use phi_scene::{
    GlobalTransform2D, GlobalTransform3D, RenderTextures, TextureCamera2D, TextureCamera3D,
};

use crate::{
    Camera2DDesc, Camera3DDesc, RenderTextureDesc, TextureView3D, ViewCamera, ViewClipPlane,
    ViewDesc,
};

pub(crate) fn texture_views(
    world: &World,
    transform_2d: fn(&World, Entity) -> Option<GlobalTransform2D>,
    transform_3d: fn(&World, Entity) -> Option<GlobalTransform3D>,
) -> Vec<ViewDesc> {
    let mut views: Vec<_> = world
        .query::<TextureCamera3D>()
        .into_iter()
        .filter(|(_, camera)| camera.active)
        .filter_map(|(entity, camera)| {
            if let Err(error) = camera.validate_projection() {
                tracing::warn!(?entity, %error, "Skip texture camera");
                return None;
            }
            let GlobalTransform3D(affine) = transform_3d(world, entity)?;
            let position = affine.translation.into();
            let forward = affine.transform_vector3(Vec3::NEG_Z).try_normalize()?;
            let up = affine.transform_vector3(Vec3::Y).try_normalize()?;
            if forward.cross(up).length_squared() < f32::EPSILON {
                return None;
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
            let clip_plane = match camera
                .clip_plane
                .map(|plane| ViewClipPlane::from_world(plane, &description))
                .transpose()
            {
                Ok(plane) => plane,
                Err(error) => {
                    tracing::warn!(?entity, %error, "Skip texture camera");
                    return None;
                }
            };
            Some(ViewDesc {
                entity,
                target: camera.target,
                order: camera.order,
                camera: ViewCamera::ThreeD(TextureView3D {
                    camera: description,
                    clear: camera.clear,
                    clip_plane,
                }),
            })
        })
        .collect();
    views.extend(
        world
            .query::<TextureCamera2D>()
            .into_iter()
            .filter(|(_, camera)| camera.active)
            .filter_map(|(entity, camera)| {
                if let Err(error) = camera.validate_projection() {
                    tracing::warn!(?entity, %error, "Skip texture camera");
                    return None;
                }
                let position = transform_2d(world, entity)?.affine.translation;
                Some(ViewDesc {
                    entity,
                    target: camera.target,
                    order: camera.order,
                    camera: ViewCamera::TwoD(Camera2DDesc {
                        position,
                        half_height: camera.half_height,
                        clear_color: camera.clear_color,
                        layer_mask: camera.layers,
                    }),
                })
            }),
    );
    views.sort_by_key(|view| (view.order, view.entity.to_u64()));
    views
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
