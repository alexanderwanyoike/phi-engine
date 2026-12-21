use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use phi_scene::TextureLink;
use phi_ui::{UiGraphic, UiImage};

use crate::ui_draw_set::UiDrawSet;
use crate::ui_pass::RenderTextureColour;
use crate::ui_shape_instance::UiShapeInstance;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct UiImageInstance {
    rect: [f32; 4],
    tint: [f32; 4],
    /// 1 when the shader applies the exposure and the tone map to a render texture.
    render_texture: u32,
}

impl UiImageInstance {
    pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Uint32];

    fn new(image: &UiImage, render_textures: RenderTextureColour) -> Self {
        Self {
            rect: [
                image.rect.x,
                image.rect.y,
                image.rect.width,
                image.rect.height,
            ],
            tint: image.tint.to_linear(),
            render_texture: u32::from(
                render_textures == RenderTextureColour::ToneMapped
                    && matches!(image.source, TextureLink::Render(_)),
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum UiRunKind {
    Shapes,
    Image(TextureLink),
}

pub(crate) struct UiRun {
    pub(crate) kind: UiRunKind,
    pub(crate) instances: Range<u32>,
}

pub(crate) struct UiBatches {
    pub(crate) shapes: Vec<UiShapeInstance>,
    pub(crate) images: Vec<UiImageInstance>,
    pub(crate) layers: Vec<Vec<UiRun>>,
}

impl UiBatches {
    pub(crate) fn new(set: &UiDrawSet<'_>, render_textures: RenderTextureColour) -> Self {
        let mut batch = Self {
            shapes: Vec::new(),
            images: Vec::new(),
            layers: Vec::new(),
        };
        for layer in &set.layers {
            let mut runs: Vec<UiRun> = Vec::new();
            for graphic in layer.graphics {
                let (kind, index) = match graphic {
                    UiGraphic::Shape(shape) => {
                        let index = batch.shapes.len() as u32;
                        batch.shapes.push(shape.into());
                        (UiRunKind::Shapes, index)
                    }
                    UiGraphic::Image(image) => {
                        let index = batch.images.len() as u32;
                        batch
                            .images
                            .push(UiImageInstance::new(image, render_textures));
                        (UiRunKind::Image(image.source), index)
                    }
                };
                if let Some(run) = runs.last_mut().filter(|run| run.kind == kind) {
                    run.instances.end += 1;
                } else {
                    runs.push(UiRun {
                        kind,
                        instances: index..index + 1,
                    });
                }
            }
            batch.layers.push(runs);
        }
        batch
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.shapes.is_empty() && self.images.is_empty()
    }
}
