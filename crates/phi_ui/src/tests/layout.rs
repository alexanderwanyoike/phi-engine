use phi_core::Vec2;

use super::support::{
    bar, child, choice, icon, layer, layout_of, rect_of, slider_props, text, tree_of,
};
use crate::{
    Align, Anchor, ContainerProps, ElementId, ElementProps, FontPath, LayerProps, SizeToken,
    SliderProps, SpacerProps, UiColor, UiFonts, UiLayout, UiRect, UiViewport,
};

fn bar_at_anchor(anchor: Anchor, width: u32, height: u32) -> UiRect {
    let tree = tree_of(vec![
        layer(LayerProps {
            anchor,
            ..LayerProps::default()
        }),
        child(1, bar(200.0, 40.0)),
    ]);
    rect_of(&layout_of(&tree, width, height), 2)
}

#[test]
fn each_layer_stays_at_its_anchor_32_units_from_the_edges() {
    let expected = [
        (Anchor::TopLeft, 32.0, 32.0),
        (Anchor::Top, 860.0, 32.0),
        (Anchor::TopRight, 1688.0, 32.0),
        (Anchor::Left, 32.0, 520.0),
        (Anchor::Center, 860.0, 520.0),
        (Anchor::Right, 1688.0, 520.0),
        (Anchor::BottomLeft, 32.0, 1008.0),
        (Anchor::Bottom, 860.0, 1008.0),
        (Anchor::BottomRight, 1688.0, 1008.0),
    ];
    for (anchor, x, y) in expected {
        assert_eq!(
            bar_at_anchor(anchor, 1920, 1080),
            UiRect::new(x, y, 200.0, 40.0),
            "{anchor:?}"
        );
    }
}

#[test]
fn anchors_and_sizes_follow_the_scale() {
    assert_eq!(
        bar_at_anchor(Anchor::BottomRight, 3840, 2160),
        UiRect::new(3376.0, 2016.0, 400.0, 80.0)
    );
}

#[test]
fn the_offset_moves_a_layer_from_its_anchor() {
    let tree = tree_of(vec![
        layer(LayerProps {
            offset: Vec2::new(10.0, 20.0),
            ..LayerProps::default()
        }),
        child(1, bar(200.0, 40.0)),
    ]);
    assert_eq!(
        rect_of(&layout_of(&tree, 3840, 2160), 2),
        UiRect::new(84.0, 104.0, 400.0, 80.0)
    );
}

#[test]
fn a_row_puts_its_children_side_by_side_with_gap_and_padding() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Row(ContainerProps {
                gap: 8.0,
                padding: 10.0,
                ..ContainerProps::default()
            }),
        ),
        child(2, bar(100.0, 20.0)),
        child(2, bar(50.0, 30.0)),
        child(2, bar(70.0, 20.0)),
    ]);
    let layout = layout_of(&tree, 1920, 1080);

    assert_eq!(rect_of(&layout, 2), UiRect::new(32.0, 32.0, 256.0, 50.0));
    assert_eq!(rect_of(&layout, 3), UiRect::new(42.0, 42.0, 100.0, 20.0));
    assert_eq!(rect_of(&layout, 4), UiRect::new(150.0, 42.0, 50.0, 30.0));
    assert_eq!(rect_of(&layout, 5), UiRect::new(208.0, 42.0, 70.0, 20.0));
}

fn column_with_align(align: Align) -> UiLayout {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                gap: 8.0,
                padding: 10.0,
                align,
                ..ContainerProps::default()
            }),
        ),
        child(2, bar(100.0, 20.0)),
        child(2, bar(50.0, 30.0)),
    ]);
    layout_of(&tree, 1920, 1080)
}

#[test]
fn a_column_puts_its_children_one_below_the_other() {
    let layout = column_with_align(Align::Start);

    assert_eq!(rect_of(&layout, 2), UiRect::new(32.0, 32.0, 120.0, 78.0));
    assert_eq!(rect_of(&layout, 3), UiRect::new(42.0, 42.0, 100.0, 20.0));
    assert_eq!(rect_of(&layout, 4), UiRect::new(42.0, 70.0, 50.0, 30.0));
}

#[test]
fn a_column_aligns_its_children_across_its_direction() {
    assert_eq!(
        rect_of(&column_with_align(Align::Center), 4),
        UiRect::new(67.0, 70.0, 50.0, 30.0)
    );
    assert_eq!(
        rect_of(&column_with_align(Align::End), 4),
        UiRect::new(92.0, 70.0, 50.0, 30.0)
    );
}

#[test]
fn a_wrapping_row_moves_children_that_do_not_fit_to_a_new_line() {
    let wide_bar = || bar(600.0, 20.0);
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Row(ContainerProps {
                gap: 8.0,
                wrap: true,
                ..ContainerProps::default()
            }),
        ),
        child(2, wide_bar()),
        child(2, wide_bar()),
        child(2, wide_bar()),
        child(2, wide_bar()),
    ]);
    let layout = layout_of(&tree, 1920, 1080);

    assert_eq!(rect_of(&layout, 5), UiRect::new(1248.0, 32.0, 600.0, 20.0));
    assert_eq!(rect_of(&layout, 6), UiRect::new(32.0, 60.0, 600.0, 20.0));
}

#[test]
fn an_icon_and_a_fixed_spacer_take_their_size() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, icon(24.0)),
        child(
            1,
            ElementProps::Spacer(SpacerProps {
                size: 16.0,
                grow: false,
            }),
        ),
        child(1, bar(100.0, 20.0)),
    ]);
    let layout = layout_of(&tree, 1920, 1080);

    assert_eq!(rect_of(&layout, 2), UiRect::new(32.0, 32.0, 24.0, 24.0));
    assert_eq!(rect_of(&layout, 4), UiRect::new(32.0, 72.0, 100.0, 20.0));
}

#[test]
fn a_growing_spacer_takes_the_free_space_of_its_row() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Column(ContainerProps {
                align: Align::Stretch,
                ..ContainerProps::default()
            }),
        ),
        child(2, bar(400.0, 20.0)),
        child(2, ElementProps::Row(ContainerProps::default())),
        child(4, icon(20.0)),
        child(
            4,
            ElementProps::Spacer(SpacerProps {
                size: 0.0,
                grow: true,
            }),
        ),
        child(4, icon(20.0)),
    ]);
    let layout = layout_of(&tree, 1920, 1080);

    assert_eq!(rect_of(&layout, 7), UiRect::new(412.0, 52.0, 20.0, 20.0));
}

#[test]
fn layout_runs_only_after_an_element_the_window_or_the_text_scale_changed() {
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, bar(200.0, 40.0)),
    ]);
    let mut layout = UiLayout::default();
    let window = UiViewport::default();
    let mut fonts = UiFonts::new();

    assert!(layout.update(&tree, &window, &mut fonts), "the first frame");
    assert!(
        !layout.update(&tree, &window, &mut fonts),
        "nothing changed"
    );

    tree.update(ElementId(2), bar(300.0, 40.0))
        .expect("the bar exists");
    assert!(
        layout.update(&tree, &window, &mut fonts),
        "an element changed"
    );
    assert_eq!(rect_of(&layout, 2).width, 300.0);
    assert!(
        !layout.update(&tree, &window, &mut fonts),
        "nothing changed"
    );

    let resized = UiViewport::new(2560, 1440, 1.0);
    assert!(
        layout.update(&tree, &resized, &mut fonts),
        "the window changed"
    );
    let larger_text = UiViewport {
        text_scale: 2.0,
        ..resized
    };
    assert!(
        layout.update(&tree, &larger_text, &mut fonts),
        "the text scale changed"
    );
    assert!(
        !layout.update(&tree, &larger_text, &mut fonts),
        "nothing changed"
    );
}

#[test]
fn layout_does_not_run_after_a_change_that_keeps_the_size_and_the_place_of_each_element() {
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, bar(200.0, 40.0)),
        child(1, text("Night 1 of 3", SizeToken::Heading)),
        child(1, icon(20.0)),
    ]);
    let mut layout = UiLayout::default();
    let window = UiViewport::default();
    let mut fonts = UiFonts::new();
    assert!(layout.update(&tree, &window, &mut fonts), "the first frame");

    let low_oil = UiColor::hex(0xD9573D);
    let mut emptier = bar(200.0, 40.0);
    if let ElementProps::Bar(props) = &mut emptier {
        props.value = 0.1;
        props.fill = low_oil;
    }
    tree.update(ElementId(2), emptier).expect("the bar exists");
    let mut dim_text = text("Night 1 of 3", SizeToken::Heading);
    if let ElementProps::Text(props) = &mut dim_text {
        props.color = low_oil;
    }
    tree.update(ElementId(3), dim_text)
        .expect("the text exists");
    let mut lit_icon = icon(20.0);
    if let ElementProps::Icon(props) = &mut lit_icon {
        props.color = low_oil;
    }
    tree.update(ElementId(4), lit_icon)
        .expect("the icon exists");
    tree.update(
        ElementId(1),
        ElementProps::Layer(LayerProps {
            order: 3,
            ..LayerProps::default()
        }),
    )
    .expect("the layer exists");
    assert!(
        !layout.update(&tree, &window, &mut fonts),
        "a value, a colour and a draw order change only the draw list"
    );

    tree.update(ElementId(3), text("Night 2 of 3", SizeToken::Heading))
        .expect("the text exists");
    assert!(
        layout.update(&tree, &window, &mut fonts),
        "a new text can change the size of its element"
    );
}

#[test]
fn layout_runs_after_a_choice_selects_another_option_or_a_layer_hides() {
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, choice(&["Low", "High"], 0)),
    ]);
    let mut layout = UiLayout::default();
    let window = UiViewport::default();
    let mut fonts = UiFonts::new();
    layout.update(&tree, &window, &mut fonts);

    tree.update(ElementId(2), choice(&["Low", "High"], 1))
        .expect("the choice exists");
    assert!(
        layout.update(&tree, &window, &mut fonts),
        "the layout shapes the selected option"
    );

    tree.update(
        ElementId(1),
        ElementProps::Layer(LayerProps {
            visible: false,
            ..LayerProps::default()
        }),
    )
    .expect("the layer exists");
    assert!(
        layout.update(&tree, &window, &mut fonts),
        "a hidden layer has no layout"
    );
    assert_eq!(layout.rect(ElementId(2)), None);
}

#[test]
fn layout_runs_after_each_change_that_can_move_or_resize_an_element() {
    let column = ContainerProps {
        padding: 10.0,
        ..ContainerProps::default()
    };
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, ElementProps::Column(column.clone())),
        child(2, text("Oil", SizeToken::Body)),
        child(2, ElementProps::Slider(slider_props(0.0, 1.0, 0.1, 0.5))),
        child(2, choice(&["Low", "High"], 0)),
    ]);
    let mut layout = UiLayout::default();
    let window = UiViewport::default();
    let mut fonts = UiFonts::new();
    layout.update(&tree, &window, &mut fonts);

    let changes = [
        (
            1,
            ElementProps::Layer(LayerProps {
                anchor: Anchor::Center,
                ..LayerProps::default()
            }),
        ),
        (
            1,
            ElementProps::Layer(LayerProps {
                anchor: Anchor::Center,
                offset: Vec2::new(0.0, 40.0),
                ..LayerProps::default()
            }),
        ),
        (
            2,
            ElementProps::Column(ContainerProps {
                padding: 20.0,
                ..column
            }),
        ),
        (3, text("Oil", SizeToken::Heading)),
        (
            4,
            ElementProps::Slider(SliderProps {
                track_width: 300.0,
                ..slider_props(0.0, 1.0, 0.1, 0.5)
            }),
        ),
        // A choice has the width of its widest option, also when that option is not selected.
        (5, choice(&["Low", "Very high"], 0)),
    ];
    for (id, props) in changes {
        let changed = format!("{props:?}");
        tree.update(ElementId(id), props)
            .expect("the element exists");
        assert!(layout.update(&tree, &window, &mut fonts), "{changed}");
    }
}

#[test]
fn a_hidden_layer_has_no_layout() {
    let tree = tree_of(vec![
        layer(LayerProps {
            visible: false,
            ..LayerProps::default()
        }),
        child(1, bar(200.0, 40.0)),
    ]);
    let layout = layout_of(&tree, 1920, 1080);

    assert_eq!(layout.rect(ElementId(1)), None);
    assert_eq!(layout.rect(ElementId(2)), None);
}

#[test]
fn layout_runs_for_a_new_tree_with_the_same_number_of_changes() {
    let first = tree_of(vec![
        layer(LayerProps::default()),
        child(1, bar(200.0, 40.0)),
    ]);
    let second = tree_of(vec![
        layer(LayerProps::default()),
        child(1, bar(300.0, 40.0)),
    ]);
    let mut layout = UiLayout::default();
    let window = UiViewport::default();
    let mut fonts = UiFonts::new();

    layout.update(&first, &window, &mut fonts);

    assert!(
        layout.update(&second, &window, &mut fonts),
        "the tree is a different tree"
    );
    assert_eq!(rect_of(&layout, 2).width, 300.0);
}

#[test]
fn layout_runs_after_a_text_gets_another_font() {
    let font = include_bytes!("../../tests/fonts/CapFromH-Regular.ttf");
    let mut fonts = UiFonts::with_fonts([("fonts/Display-Regular.ttf", font.as_slice())])
        .expect("the test font loads");
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, text("HoHo", SizeToken::Body)),
    ]);
    let mut layout = UiLayout::default();
    let window = UiViewport::default();
    assert!(layout.update(&tree, &window, &mut fonts), "the first frame");

    let mut display = text("HoHo", SizeToken::Body);
    if let ElementProps::Text(props) = &mut display {
        props.font = Some(FontPath::new("fonts/Display-Regular.ttf"));
    }
    tree.update(ElementId(2), display).expect("the text exists");
    assert!(
        layout.update(&tree, &window, &mut fonts),
        "another font can change the size of the text"
    );
}

#[test]
fn layout_runs_after_a_choice_gets_another_font() {
    let font = include_bytes!("../../tests/fonts/CapFromH-Regular.ttf");
    let mut fonts = UiFonts::with_fonts([("fonts/Display-Regular.ttf", font.as_slice())])
        .expect("the test font loads");
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, choice(&["Ho", "HoHo"], 0)),
    ]);
    let mut layout = UiLayout::default();
    let window = UiViewport::default();
    assert!(layout.update(&tree, &window, &mut fonts), "the first frame");

    let mut display = choice(&["Ho", "HoHo"], 0);
    if let ElementProps::Choice(props) = &mut display {
        props.font = Some(FontPath::new("fonts/Display-Regular.ttf"));
    }
    tree.update(ElementId(2), display)
        .expect("the choice exists");
    assert!(
        layout.update(&tree, &window, &mut fonts),
        "another font can change the size of the options"
    );
}

#[test]
fn layout_does_not_run_after_a_text_gets_an_outline() {
    let mut tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, text("GAME OVER", SizeToken::Title)),
    ]);
    let mut layout = UiLayout::default();
    let window = UiViewport::default();
    let mut fonts = UiFonts::new();
    assert!(layout.update(&tree, &window, &mut fonts), "the first frame");

    let mut outlined = text("GAME OVER", SizeToken::Title);
    if let ElementProps::Text(props) = &mut outlined {
        props.outline = Some(crate::TextOutline {
            width: 4.0,
            color: UiColor::hex(0x15_191b),
        });
    }
    tree.update(ElementId(2), outlined)
        .expect("the text exists");
    assert!(
        !layout.update(&tree, &window, &mut fonts),
        "an outline changes only the draw list"
    );
}
