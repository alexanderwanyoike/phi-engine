use phi_render::{MaterialShaderLayout, MaterialStates};
use phi_scene::TextureLink;

use crate::material_bindings::{DrawMaterial, GameMaterialKey};
use crate::mesh_draw::MeshCull;

use super::{forward_mesh::MeshForwardPipelines, DepthPass, Pass3D};

pub(super) struct VertexDraw<'a> {
    pub(super) pipeline: &'a wgpu::RenderPipeline,
    pub(super) material: Option<&'a wgpu::BindGroup>,
}

impl Pass3D {
    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(crate) fn prepare_game_materials(
        &mut self,
        device: &wgpu::Device,
        frame: &phi_render::FrameDesc,
    ) {
        self.game_materials.prepare(device, frame);
        if frame.meshes.is_empty() {
            self.game_groups.clear();
        }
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
        pass: Option<DepthPass>,
    ) -> [Option<TextureLink>; MaterialShaderLayout::TEXTURE_COUNT] {
        self.game_materials.texture_links(key, pass)
    }

    #[cfg(not(all(not(target_arch = "wasm32"), feature = "shader-composer")))]
    pub(super) fn material_texture_links(
        &self,
        _key: Option<GameMaterialKey>,
        _pass: Option<DepthPass>,
    ) -> [Option<TextureLink>; MaterialShaderLayout::TEXTURE_COUNT] {
        [None; MaterialShaderLayout::TEXTURE_COUNT]
    }

    pub(super) fn bind_material(&self, pass: &mut wgpu::RenderPass<'_>, material: DrawMaterial) {
        #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
        if let Some(group) = self.game_groups.get(material, None) {
            pass.set_bind_group(MaterialShaderLayout::GROUP, group, &[]);
            return;
        }
        self.materials.bind(pass, material.maps);
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(super) fn vertex_draw(
        &self,
        material: DrawMaterial,
        depth: DepthPass,
        cull: MeshCull,
    ) -> Option<VertexDraw<'_>> {
        Some(VertexDraw {
            pipeline: self
                .game_materials
                .depth_pipeline(material.game?, depth, cull)?,
            material: self.game_groups.get(material, Some(depth)),
        })
    }

    #[cfg(not(all(not(target_arch = "wasm32"), feature = "shader-composer")))]
    pub(super) fn vertex_draw(
        &self,
        _material: DrawMaterial,
        _depth: DepthPass,
        _cull: MeshCull,
    ) -> Option<VertexDraw<'_>> {
        None
    }
}
