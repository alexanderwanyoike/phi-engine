use phi_core::Vec2;
use phi_ui::{
    Anchor, ContainerProps, Element, ElementId, ElementProps, LayerProps, OwnerId, SizeToken,
    TextProps, TextSize, UiColor, UiDrawList, UiFonts, UiLayout, UiTree, UiTreeError, UiViewport,
};

use crate::{FrameStats, RenderLevel, UiOverlayDesc};

const LAYER: ElementId = ElementId(1);
const PANEL: ElementId = ElementId(2);
const TEXTS: [ElementId; 5] = [
    ElementId(3),
    ElementId(4),
    ElementId(5),
    ElementId(6),
    ElementId(7),
];

/// The engine's optional stats layer. It has its own tree and layout, not the game's UI IDs.
#[derive(Debug, Default)]
pub struct FrameStatsOverlay {
    visible: bool,
    tree: UiTree,
    layout: UiLayout,
    frame: Option<UiOverlayDesc>,
}

impl FrameStatsOverlay {
    /// Shows or hides the stats layer without changing the game's UI or focus.
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    /// Whether the player has enabled the stats layer.
    pub fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn frame(&self) -> Option<&UiOverlayDesc> {
        self.visible.then_some(self.frame.as_ref()).flatten()
    }

    pub(crate) fn refresh(
        &mut self,
        stats: &FrameStats,
        viewport: &UiViewport,
        fonts: &mut UiFonts,
    ) -> Result<(), UiTreeError> {
        let labels = labels(stats);
        if self.tree.get(LAYER).is_none() {
            self.tree = tree(&labels)?;
        }
        for (id, label) in TEXTS.into_iter().zip(labels) {
            let props = text(label);
            if self.tree.get(id).map(|element| &element.props) != Some(&props) {
                self.tree.update(id, props)?;
            }
        }
        if self.layout.update(&self.tree, viewport, fonts) || self.frame.is_none() {
            let draw = UiDrawList::build(&self.tree, &self.layout, None);
            self.frame = draw.layers.into_iter().next().map(|layer| {
                let texts = layer
                    .texts
                    .iter()
                    .filter_map(|area| {
                        Some((area.element, self.layout.text(area.element)?.clone()))
                    })
                    .collect();
                UiOverlayDesc { layer, texts }
            });
        }
        Ok(())
    }
}

fn labels(stats: &FrameStats) -> [String; 5] {
    let level = match stats.level {
        RenderLevel::Full => "Full",
        RenderLevel::Standard => "Standard",
        RenderLevel::Basic => "Basic",
    };
    let adapter_label = if stats.level == RenderLevel::Basic {
        "Adapter"
    } else {
        "GPU"
    };
    [
        format!("FPS: {:.0}", stats.fps),
        format!("CPU: {:.1} ms", stats.cpu_frame_ms),
        format!("Level: {level}"),
        format!("{adapter_label}: {}", stats.adapter),
        format!(
            "Pipelines during play: {}",
            stats.pipelines_made_during_play
        ),
    ]
}

fn tree(labels: &[String; 5]) -> Result<UiTree, UiTreeError> {
    let mut tree = UiTree::new();
    let element = |parent, props| Element {
        parent,
        owner: OwnerId(0),
        props,
    };
    tree.insert(
        LAYER,
        element(
            None,
            ElementProps::Layer(LayerProps {
                anchor: Anchor::BottomRight,
                offset: Vec2::new(-16.0, -16.0),
                ..Default::default()
            }),
        ),
    )?;
    tree.insert(
        PANEL,
        element(
            Some(LAYER),
            ElementProps::Column(ContainerProps {
                gap: 4.0,
                padding: 12.0,
                background: Some(UiColor::hex(0x161a1b)),
                corner_radius: 4.0,
                ..Default::default()
            }),
        ),
    )?;
    for (id, label) in TEXTS.into_iter().zip(labels) {
        tree.insert(id, element(Some(PANEL), text(label.clone())))?;
    }
    Ok(tree)
}

fn text(content: String) -> ElementProps {
    ElementProps::Text(TextProps {
        font: None,
        content,
        size: TextSize::Token(SizeToken::Body),
        color: UiColor::hex(0xf2eee6),
        outline: None,
        emissive: TextProps::DEFAULT_EMISSIVE,
    })
}
