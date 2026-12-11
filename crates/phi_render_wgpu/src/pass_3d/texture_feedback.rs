use std::collections::HashSet;

use phi_core::Entity;
use phi_render::{FrameDesc, MeshInstanceDesc, ViewDesc};
use phi_scene::RenderTextureId;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum DrawEntity {
    Live(Entity),
    Synthetic(usize),
}

type Feedback = (Entity, RenderTextureId, DrawEntity);

/// wgpu cannot sample a texture in the pass that writes to it.
#[derive(Default)]
pub(super) struct TextureFeedback {
    previous: HashSet<Feedback>,
    current: HashSet<Feedback>,
}

impl TextureFeedback {
    pub(super) fn skip_mesh(
        &mut self,
        frame: &FrameDesc,
        view: &ViewDesc,
        index: usize,
        mesh: &MeshInstanceDesc,
    ) -> bool {
        if !mesh
            .material
            .render_texture_links()
            .any(|id| id == view.target)
        {
            return false;
        }
        let entity = mesh
            .entity
            .map_or(DrawEntity::Synthetic(index), DrawEntity::Live);
        let key = (view.entity, view.target, entity);
        if self.current.insert(key) && !self.previous.contains(&key) {
            let camera = name(frame, view.entity);
            let name = mesh
                .entity
                .map_or_else(|| format!("mesh[{index}]"), |entity| name(frame, entity));
            let target = frame
                .render_textures
                .iter()
                .find(|desc| desc.id == view.target)
                .map_or_else(|| view.target.index().to_string(), |desc| desc.name.clone());
            tracing::error!("Texture camera {camera:?} draws into render texture {target:?} and also sees {name:?}, which shows it. Put {name:?} on a view layer that the camera does not draw.");
        }
        true
    }

    pub(super) fn finish_frame(&mut self) {
        std::mem::swap(&mut self.previous, &mut self.current);
        self.current.clear();
    }
}

fn name(frame: &FrameDesc, entity: Entity) -> String {
    frame
        .texture_entity_names
        .get(&entity)
        .cloned()
        .unwrap_or_else(|| entity.to_u64().to_string())
}
