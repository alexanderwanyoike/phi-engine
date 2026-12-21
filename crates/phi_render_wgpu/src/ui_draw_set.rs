use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use phi_render::UiFrameDesc;
use phi_ui::{DrawLayer, ElementId, TextProps, UiGraphic, UiRect, UiTextArea};

/// The layers that one draw of the interface pass draws, in draw order.
pub(crate) struct UiDrawSet<'a> {
    pub(crate) layers: Vec<UiSetLayer<'a>>,
}

/// A layer of a draw set: all its graphics, and the texts of it that the draw draws.
#[derive(Clone)]
pub(crate) struct UiSetLayer<'a> {
    pub(crate) graphics: &'a [UiGraphic],
    /// The texts of the layer, or a subset that a later draw site picks, such as the texts of
    /// one emissive value.
    pub(crate) texts: Cow<'a, [UiTextArea]>,
    /// The shaped text in the namespace of the layer.
    pub(crate) buffers: &'a HashMap<ElementId, Arc<glyphon::Buffer>>,
}

impl<'a> UiDrawSet<'a> {
    /// All layers of the interface with all their texts, and the overlay last.
    #[cfg(test)]
    pub(crate) fn all(ui: &'a UiFrameDesc) -> Self {
        Self::matching(ui, |_| true)
    }

    /// The bloom layers, which draw into the scene before bloom.
    pub(crate) fn bloom_layers(ui: &'a UiFrameDesc) -> Self {
        Self::matching(ui, |layer| layer.bloom)
    }

    /// The layers without bloom and the overlay, which draw over the finished picture.
    pub(crate) fn picture_layers(ui: &'a UiFrameDesc) -> Self {
        Self::matching(ui, |layer| !layer.bloom)
    }

    /// The texts of the bloom layers with an emissive value other than 1, with no graphics. The
    /// set has one layer for each value and bloom layer with such texts, and each group gives
    /// the layers of one value.
    pub(crate) fn emissive_texts(ui: &'a UiFrameDesc) -> (Self, Vec<UiEmissiveGroup>) {
        let bloom = Self::bloom_layers(ui);
        let mut values: Vec<f32> = bloom
            .layers
            .iter()
            .flat_map(|layer| layer.texts.iter().map(|text| text.emissive))
            .filter(|&emissive| emissive != TextProps::DEFAULT_EMISSIVE)
            .collect();
        values.sort_by(f32::total_cmp);
        values.dedup();
        let mut layers = Vec::new();
        let mut groups = Vec::with_capacity(values.len());
        for emissive in values {
            let start = layers.len();
            let mut bounds: Option<UiRect> = None;
            for layer in &bloom.layers {
                let texts: Vec<UiTextArea> = layer
                    .texts
                    .iter()
                    .filter(|text| text.emissive == emissive)
                    .copied()
                    .collect();
                for text in &texts {
                    let margin = layer
                        .buffers
                        .get(&text.element)
                        .map_or(0.0, |buffer| buffer.metrics().line_height);
                    let grown = grow(text.rect, margin);
                    bounds = Some(bounds.map_or(grown, |bounds| union(bounds, grown)));
                }
                if !texts.is_empty() {
                    layers.push(UiSetLayer {
                        graphics: &[],
                        texts: Cow::Owned(texts),
                        buffers: layer.buffers,
                    });
                }
            }
            groups.push(UiEmissiveGroup {
                emissive,
                layers: start..layers.len(),
                bounds: bounds.expect("a value comes from a text"),
            });
        }
        (Self { layers }, groups)
    }

    fn matching(ui: &'a UiFrameDesc, draws: impl Fn(&DrawLayer) -> bool) -> Self {
        Self {
            layers: ui
                .layers()
                .filter(|(layer, _)| draws(layer))
                .map(|(layer, buffers)| UiSetLayer {
                    graphics: &layer.graphics,
                    texts: Cow::Borrowed(&layer.texts),
                    buffers,
                })
                .collect(),
        }
    }

    pub(crate) fn has_text(&self) -> bool {
        self.layers.iter().any(|layer| !layer.texts.is_empty())
    }
}

/// The layers of an emissive draw set that hold the texts of one emissive value.
pub(crate) struct UiEmissiveGroup {
    pub(crate) emissive: f32,
    pub(crate) layers: Range<usize>,
    /// The part of the target where these texts can draw: their boxes, each grown by one line
    /// height. A glyph can draw outside its box, such as the hook of an italic letter, and an
    /// outline adds at most 16 UI units, which is less than the line height of the smallest
    /// text.
    pub(crate) bounds: UiRect,
}

fn grow(rect: UiRect, margin: f32) -> UiRect {
    UiRect::new(
        rect.x - margin,
        rect.y - margin,
        rect.width + 2.0 * margin,
        rect.height + 2.0 * margin,
    )
}

fn union(a: UiRect, b: UiRect) -> UiRect {
    let (left, top) = (a.x.min(b.x), a.y.min(b.y));
    let right = (a.x + a.width).max(b.x + b.width);
    let bottom = (a.y + a.height).max(b.y + b.height);
    UiRect::new(left, top, right - left, bottom - top)
}
