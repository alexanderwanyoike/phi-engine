use super::support::{bar, child, layer, layout_of, tree_of};
use crate::{ContainerProps, ElementId, ElementProps, LayerProps, Overflow, UiRect, UiTree};

fn row_of_wide_bars(wrap: bool) -> UiTree {
    tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Row(ContainerProps {
                wrap,
                ..ContainerProps::default()
            }),
        ),
        child(2, bar(600.0, 20.0)),
        child(2, bar(600.0, 20.0)),
        child(2, bar(600.0, 20.0)),
        child(2, bar(600.0, 20.0)),
    ])
}

#[test]
fn the_overflow_report_finds_the_elements_outside_the_screen() {
    let layout = layout_of(&row_of_wide_bars(false), 1280, 720);

    assert_eq!(
        layout.overflow_report(),
        vec![
            Overflow {
                element: ElementId(1),
                rect: UiRect::new(24.0, 24.0, 1800.0, 15.0)
            },
            Overflow {
                element: ElementId(2),
                rect: UiRect::new(24.0, 24.0, 1800.0, 15.0)
            },
            Overflow {
                element: ElementId(5),
                rect: UiRect::new(924.0, 24.0, 450.0, 15.0)
            },
            Overflow {
                element: ElementId(6),
                rect: UiRect::new(1374.0, 24.0, 450.0, 15.0)
            },
        ]
    );
}

#[test]
fn the_overflow_report_is_empty_when_all_elements_fit() {
    let layout = layout_of(&row_of_wide_bars(true), 1280, 720);

    assert_eq!(layout.overflow_report(), vec![]);
}
