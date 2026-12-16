use phi_render::MaterialShaderLayout;

use super::{DepthPass, MeshDrawRange, Pass3D};

impl Pass3D {
    pub(crate) fn draw_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        draw_ranges: &[MeshDrawRange],
    ) {
        if let Some(mut pass) = self.shadows.begin(encoder) {
            for index in 0..self.shadows.slot_count() {
                self.shadows.set_slot(&mut pass, index);
                pass.set_vertex_buffer(1, self.main.instance_buf.slice(..));
                for draw in draw_ranges {
                    let mut ranges = draw.shadow_ranges(index).peekable();
                    if ranges.peek().is_none() {
                        continue;
                    }
                    let game = self.vertex_draw(
                        draw.pass.material.for_shadow(),
                        DepthPass::Shadow,
                        draw.pass.cull,
                    );
                    self.shadows.bind_draw(
                        &mut pass,
                        index,
                        draw.joint_offset,
                        game.as_ref().map(|game| game.pipeline),
                    );
                    if let Some(group) = game.and_then(|game| game.material) {
                        pass.set_bind_group(MaterialShaderLayout::GROUP, group, &[]);
                    }
                    self.draw_mesh(&mut pass, draw, ranges);
                }
            }
        }
    }

    pub(crate) fn draw_ao(&self, encoder: &mut wgpu::CommandEncoder, ranges: &[MeshDrawRange]) {
        if let Some(ao) = &self.ao {
            if let Some(mut pass) = ao.begin(encoder) {
                pass.set_vertex_buffer(1, self.main.instance_buf.slice(..));
                for draw in ranges.iter().filter(|draw| {
                    draw.pass.visible
                        && !draw.pass.transparent
                        && draw.pass.material.game.is_none_or(|key| key.is_primary())
                }) {
                    let default = ao.prepass_pipeline(draw.pass.cull, draw.joint_offset.is_some());
                    let game = self.vertex_draw(
                        draw.pass.material,
                        DepthPass::AmbientOcclusion,
                        draw.pass.cull,
                    );
                    pass.set_pipeline(game.as_ref().map_or(default, |game| game.pipeline));
                    self.main.scene_bindings.bind(&mut pass, draw.joint_offset);
                    if let Some(group) = game.and_then(|game| game.material) {
                        pass.set_bind_group(MaterialShaderLayout::GROUP, group, &[]);
                    } else {
                        self.materials.bind(&mut pass, draw.pass.material.maps);
                    }
                    self.draw_mesh(&mut pass, draw, std::iter::once(draw.instances.clone()));
                }
            }
            ao.compute(encoder);
        }
    }
}
