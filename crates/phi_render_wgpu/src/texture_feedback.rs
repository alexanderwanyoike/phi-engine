use std::collections::HashSet;

use phi_core::Entity;
use phi_render::{FrameDesc, MeshInstanceDesc, SpriteDesc, TextureCameraKind, ViewDesc, ViewSkip};
use phi_scene::{RenderTextureId, TextureLink};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum DrawEntity {
    Live(Entity),
    SyntheticMesh(usize),
    SyntheticSprite(usize),
}

type Feedback = (Entity, RenderTextureId, DrawEntity);

/// wgpu cannot sample a texture in the pass that writes to it.
#[derive(Default)]
pub(crate) struct TextureFeedback {
    reported: HashSet<Feedback>,
    skipped: HashSet<(Entity, TextureCameraKind, ViewSkip)>,
}

impl TextureFeedback {
    pub(crate) fn report_skips(&mut self, frame: &FrameDesc) {
        self.skipped
            .retain(|(entity, _, _)| frame.texture_entity_names.contains_key(entity));
        for view in &frame.skipped_views {
            self.report_skip(frame, view.entity, view.kind, view.reason);
        }
    }

    pub(crate) fn report_skip(
        &mut self,
        frame: &FrameDesc,
        entity: Entity,
        kind: TextureCameraKind,
        reason: ViewSkip,
    ) {
        if reason == ViewSkip::Inactive || !self.skipped.insert((entity, kind, reason)) {
            return;
        }
        let camera = name(frame, entity);
        if reason == ViewSkip::CameraSide {
            tracing::debug!(?entity, %camera, %reason, "Skip texture camera");
        } else {
            tracing::warn!(?entity, %camera, %reason, "Skip texture camera");
        }
    }

    pub(crate) fn skip_mesh(
        &mut self,
        frame: &FrameDesc,
        view: &ViewDesc,
        index: usize,
        mesh: &MeshInstanceDesc,
        extra: impl IntoIterator<Item = Option<TextureLink>>,
    ) -> bool {
        if !mesh
            .material
            .render_texture_links()
            .chain(extra.into_iter().filter_map(|link| match link {
                Some(TextureLink::Render(id)) => Some(id),
                _ => None,
            }))
            .any(|id| id == view.target)
        {
            return false;
        }
        self.report(
            frame,
            view,
            mesh.entity
                .map_or(DrawEntity::SyntheticMesh(index), DrawEntity::Live),
        );
        true
    }

    pub(crate) fn skip_sprite(
        &mut self,
        frame: &FrameDesc,
        view: &ViewDesc,
        index: usize,
        sprite: &SpriteDesc,
    ) -> bool {
        if sprite.image != Some(TextureLink::Render(view.target)) {
            return false;
        }
        self.report(
            frame,
            view,
            sprite
                .entity
                .map_or(DrawEntity::SyntheticSprite(index), DrawEntity::Live),
        );
        true
    }

    fn report(&mut self, frame: &FrameDesc, view: &ViewDesc, entity: DrawEntity) {
        let key = (view.entity, view.target, entity);
        if self.reported.insert(key) {
            let camera = name(frame, view.entity);
            let name = match entity {
                DrawEntity::Live(entity) => name(frame, entity),
                DrawEntity::SyntheticMesh(index) => format!("mesh[{index}]"),
                DrawEntity::SyntheticSprite(index) => format!("sprite[{index}]"),
            };
            let target = frame
                .render_textures
                .iter()
                .find(|desc| desc.id == view.target)
                .map_or_else(|| view.target.index().to_string(), |desc| desc.name.clone());
            tracing::error!("Texture camera {camera:?} draws into render texture {target:?} and also sees {name:?}, which shows it. Put {name:?} on a view layer that the camera does not draw.");
        }
    }
}

fn name(frame: &FrameDesc, entity: Entity) -> String {
    frame
        .texture_entity_names
        .get(&entity)
        .cloned()
        .unwrap_or_else(|| entity.to_u64().to_string())
}
