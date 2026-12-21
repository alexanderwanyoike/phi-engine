//! The renderer's debug overlay is independent of the game's interface.

use std::time::Duration;

use phi_core::App;
use phi_render::{FrameDesc, FrameStats, FrameStatsOverlay, RenderInfo, RenderLevel, RenderPlugin};
use phi_ui::{
    Element, ElementId, ElementProps, LayerProps, OwnerId, TextProps, UiColor, UiPlugin, UiTree,
};

#[test]
fn the_stats_overlay_is_hidden_until_toggled_and_keeps_game_layers() {
    let mut app = App::new();
    app.add_plugin(UiPlugin).add_plugin(RenderPlugin);
    let mut stats = FrameStats::new(RenderInfo {
        level: RenderLevel::Standard,
        adapter: "Test GPU".to_owned(),
    });
    stats.record_timing(Duration::from_nanos(16_666_667), Duration::from_millis(12));
    app.world.insert_resource(stats);
    let tree = app
        .world
        .get_resource_mut::<UiTree>()
        .expect("the game tree");
    tree.insert(
        ElementId(1),
        Element {
            parent: None,
            owner: OwnerId(1),
            props: ElementProps::Layer(LayerProps::default()),
        },
    )
    .expect("game layer");
    tree.insert(
        ElementId(2),
        Element {
            parent: Some(ElementId(1)),
            owner: OwnerId(1),
            props: ElementProps::Text(TextProps {
                font: None,
                content: "Game text".to_owned(),
                size: Default::default(),
                color: UiColor::hex(0xffffff),
                outline: None,
                emissive: 1.0,
            }),
        },
    )
    .expect("game text");
    app.tick(1.0 / 60.0);
    let hidden = app
        .world
        .get_resource::<FrameDesc>()
        .expect("the first frame");
    assert!(hidden.ui.overlay.is_none());
    assert_eq!(hidden.ui.draw_list.layers.len(), 1);
    assert_eq!(hidden.ui.texts.len(), 1);

    app.world
        .resource_or_default::<FrameStatsOverlay>()
        .toggle();
    app.tick(1.0 / 60.0);
    let visible = app
        .world
        .get_resource::<FrameDesc>()
        .expect("the next frame");
    assert_eq!(visible.ui.draw_list.layers.len(), 1);
    assert_eq!(visible.ui.texts.len(), 1);
    let overlay = visible
        .ui
        .overlay
        .as_ref()
        .expect("the separate stats layer");
    let labels: Vec<_> = overlay
        .layer
        .texts
        .iter()
        .map(|area| {
            overlay.texts[&area.element]
                .layout_runs()
                .map(|run| run.text)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    assert!(
        labels.iter().any(|label| label.contains("60")),
        "{labels:?}"
    );
    assert!(
        labels.iter().any(|label| label.contains("12.0")),
        "{labels:?}"
    );
    assert!(
        labels.iter().any(|label| label.contains("Standard")),
        "{labels:?}"
    );
    assert!(
        labels.iter().any(|label| label.contains("Test GPU")),
        "{labels:?}"
    );
    assert!(
        labels
            .iter()
            .any(|label| label.contains("Pipelines") && label.contains('0')),
        "{labels:?}"
    );

    app.world
        .resource_or_default::<FrameStatsOverlay>()
        .toggle();
    app.tick(1.0 / 60.0);
    let hidden = app
        .world
        .get_resource::<FrameDesc>()
        .expect("the last frame");
    assert!(hidden.ui.overlay.is_none());
    assert_eq!(hidden.ui.draw_list.layers.len(), 1);
    assert_eq!(hidden.ui.texts.len(), 1);
}
