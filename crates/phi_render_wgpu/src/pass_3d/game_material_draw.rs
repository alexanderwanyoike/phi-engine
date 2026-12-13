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

#[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
impl super::game_material_pipelines::GameMaterialPipelines {
    pub(super) fn forward_links(
        &self,
        key: Option<GameMaterialKey>,
    ) -> impl Iterator<Item = Option<TextureLink>> + '_ {
        key.into_iter().flat_map(move |key| {
            (0..=self.passes(key).len()).flat_map(move |pass| {
                self.texture_links(Some(GameMaterialKey { pass, ..key }), None)
            })
        })
    }

    // Godot 4.4 next_pass (MIT) informs the repeated draw. Reuse the uploaded pose and instances.
    pub(super) fn add_passes(&self, ranges: &mut Vec<super::MeshDrawRange>) {
        use phi_scene::PassCull;
        let mut extra = Vec::new();
        for draw in ranges
            .iter()
            .filter(|draw| draw.pass.visible && !draw.pass.transparent)
        {
            let Some(key) = draw.pass.material.game else {
                continue;
            };
            for (index, pass) in self.passes(key).iter().enumerate() {
                let cull = match (pass.cull, key.mirrored) {
                    (PassCull::None, _) => MeshCull::None,
                    (PassCull::Front, false) | (PassCull::Back, true) => MeshCull::Front,
                    (PassCull::Back, false) | (PassCull::Front, true) => MeshCull::Back,
                };
                let mut material = draw.pass.material;
                material.game = Some(GameMaterialKey {
                    pass: index + 1,
                    ..key
                });
                extra.push(super::MeshDrawRange {
                    mesh: draw.mesh,
                    pass: crate::mesh_draw::MeshPass {
                        material,
                        cull,
                        ..draw.pass
                    },
                    instances: draw.instances.clone(),
                    casters: Vec::new(),
                    joint_offset: draw.joint_offset,
                });
            }
        }
        if !extra.is_empty() {
            let at = ranges
                .iter()
                .position(|draw| draw.pass.transparent)
                .unwrap_or(ranges.len());
            ranges.splice(at..at, extra);
        }
    }
}
