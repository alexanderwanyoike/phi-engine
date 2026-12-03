//! SPIKE: a UiText with no glyphon, to measure the wasm size of glyphon. It draws no text.

use phi_ui::{UiDrawList, UiFonts, UiLayout};

use crate::ui_text_error::UiTextError;

#[derive(Debug, thiserror::Error)]
#[error("no text renderer")]
pub(crate) struct TextRenderError;

pub(crate) struct UiText;

impl UiText {
    pub(crate) fn new(
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _output_format: wgpu::TextureFormat,
    ) -> Self {
        Self
    }

    pub(crate) fn prepare(
        &mut self,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _draw_list: &UiDrawList,
        _fonts: &mut UiFonts,
        _layout: &UiLayout,
        _size: (u32, u32),
    ) -> Result<(), UiTextError> {
        Ok(())
    }

    pub(crate) fn render(
        &self,
        _layer: usize,
        _rpass: &mut wgpu::RenderPass<'_>,
    ) -> Result<(), TextRenderError> {
        Ok(())
    }

    pub(crate) fn finish_frame(&mut self) {}
}
