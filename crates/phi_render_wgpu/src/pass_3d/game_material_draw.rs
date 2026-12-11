use phi_render::{MaterialShaderLayout, MaterialStates};
use phi_scene::TextureLink;

use crate::material_bindings::{DrawMaterial, GameMaterialKey};

use super::{forward_mesh::MeshForwardPipelines, Pass3D};

impl Pass3D {
    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(crate) fn prepare_game_materials(
        &mut self,
        device: &wgpu::Device,
        frame: &phi_render::FrameDesc,
    ) {
        self.game_materials.prepare(device, frame);
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(super) fn material_pipelines(
        &self,
        key: Option<GameMaterialKey>,
        texture: bool,
    ) -> Option<&MeshForwardPipelines> {
        self.game_materials.get(key?, texture)
    }

    #[cfg(not(all(not(target_arch = "wasm32"), feature = "shader-composer")))]
    pub(super) fn material_pipelines(
        &self,
        _key: Option<GameMaterialKey>,
        _texture: bool,
    ) -> Option<&MeshForwardPipelines> {
        None
    }

    pub(crate) fn material_states(&self) -> MaterialStates {
        #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
        {
            self.game_materials.states()
        }
        #[cfg(not(all(not(target_arch = "wasm32"), feature = "shader-composer")))]
        {
            MaterialStates::default()
        }
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(super) fn material_texture_links(
        &self,
        key: Option<GameMaterialKey>,
    ) -> [Option<TextureLink>; MaterialShaderLayout::TEXTURE_COUNT] {
        self.game_materials.texture_links(key)
    }

    #[cfg(not(all(not(target_arch = "wasm32"), feature = "shader-composer")))]
    pub(super) fn material_texture_links(
        &self,
        _key: Option<GameMaterialKey>,
    ) -> [Option<TextureLink>; MaterialShaderLayout::TEXTURE_COUNT] {
        [None; MaterialShaderLayout::TEXTURE_COUNT]
    }

    pub(super) fn bind_material(&self, pass: &mut wgpu::RenderPass<'_>, material: DrawMaterial) {
        #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
        if let Some(group) = self.game_groups.get(material) {
            pass.set_bind_group(MaterialShaderLayout::GROUP, group, &[]);
            return;
        }
        self.materials.bind(pass, material.maps);
    }
}
