use phi_core::App;
use phi_input::{GamepadAxis, GamepadButton, KeyCode, MouseButton};

use super::focus_support::{
    app_with, centre_of, events, events_of_key, focused, input, ndc_of, part_of, set_pad, tap_key,
    FRAME,
};
use super::support::{
    bar, button, child, choice, choice_props, layer, layout_of, rect_of, stretched_column, text,
    tree_of, MARK,
};
use crate::{
    ChoiceProps, Element, ElementId, ElementProps, FontPath, LayerProps, ShapeKind, SizeToken,
    UiColor, UiDrawList, UiEvent, UiEventKind, UiFonts, UiLayout, UiTree, UiValue, UiViewport,
};

const SIZES: [&str; 3] = ["100%", "150%", "200%"];

/// A modal layer with a choice of text sizes (ID 3) and a button below it (ID 5).
fn text_size_menu(selected: usize) -> Vec<Element> {
    vec![
        layer(LayerProps {
            modal: true,
            ..LayerProps::default()
        }),
        child(1, stretched_column()),
        child(2, choice(&SIZES, selected)),
        child(3, text("Text size", SizeToken::Body)),
        child(2, button(false)),
        child(5, bar(200.0, 20.0)),
    ]
}

fn change(selected: usize) -> UiEvent {
    UiEvent {
        id: ElementId(3),
        kind: UiEventKind::Change {
            value: UiValue::Index(selected),
        },
    }
}

/// The modal menu gives the focus to the choice in the second frame.
fn focused_menu(selected: usize) -> App {
    let mut app = app_with(text_size_menu(selected));
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(3));
    app
}

/// The arrow shapes in the value part of the choice.
fn arrows(tree: &UiTree, layout: &UiLayout) -> Vec<(ShapeKind, crate::UiRect)> {
    let draw_list = UiDrawList::build(tree, layout, None);
    draw_list.layers[0]
        .shapes()
        .filter(|shape| matches!(shape.kind, ShapeKind::ArrowLeft | ShapeKind::ArrowRight))
        .map(|shape| (shape.kind, shape.rect))
        .collect()
}

/// Presses and releases the left button at two points in physical pixels.
fn click(app: &mut App, press: (f32, f32), release: (f32, f32)) -> Vec<UiEvent> {
    let point = ndc_of(app, press.0, press.1);
    input(app).set_mouse_ndc(point);
    app.tick(FRAME);
    input(app).set_mouse_button(MouseButton::Left, true);
    app.tick(FRAME);
    let point = ndc_of(app, release.0, release.1);
    input(app).set_mouse_ndc(point);
    app.tick(FRAME);
    input(app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    events(app)
}

/// The centres of the left and the right arrows of the choice, in physical pixels.
fn arrow_centres(app: &App) -> [(f32, f32); 2] {
    let part = part_of(app, 3);
    let y = part.y + part.height / 2.0;
    [(part.x + 8.0, y), (part.x + part.width - 8.0, y)]
}

#[test]
fn a_choice_is_as_wide_as_its_widest_option_with_its_arrows() {
    let widths: Vec<f32> = (0..3)
        .map(|selected| {
            let tree = tree_of(text_size_menu(selected));
            let layout = layout_of(&tree, 1920, 1080);
            let control = rect_of(&layout, 3);
            let part = layout
                .part(ElementId(3))
                .expect("the choice has a value part");
            assert_eq!(part.x + part.width, control.x + control.width - 10.0);
            assert!(
                layout.text(ElementId(3)).is_some(),
                "the layout shapes the selected option"
            );
            part.width
        })
        .collect();
    assert_eq!(widths[0], widths[1]);
    assert_eq!(widths[1], widths[2]);
}

#[test]
fn a_choice_shows_an_arrow_only_where_another_option_is() {
    let kinds = |selected| {
        let tree = tree_of(text_size_menu(selected));
        let layout = layout_of(&tree, 1920, 1080);
        arrows(&tree, &layout)
            .into_iter()
            .map(|(kind, _)| kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(0), [ShapeKind::ArrowRight]);
    assert_eq!(kinds(1), [ShapeKind::ArrowLeft, ShapeKind::ArrowRight]);
    assert_eq!(kinds(2), [ShapeKind::ArrowLeft]);
}

#[test]
fn a_choice_draws_its_arrows_at_the_ends_of_its_part_and_its_option_between_them() {
    let tree = tree_of(text_size_menu(1));
    let layout = layout_of(&tree, 1920, 1080);
    let part = layout.part(ElementId(3)).unwrap();

    let found = arrows(&tree, &layout);
    let (left, right) = (found[0].1, found[1].1);
    assert_eq!((left.width, left.height), (16.0, 20.0));
    assert_eq!(left.x, part.x);
    assert_eq!(right.x + right.width, part.x + part.width);
    assert_eq!(left.y + left.height / 2.0, part.y + part.height / 2.0);

    let draw_list = UiDrawList::build(&tree, &layout, None);
    let option = draw_list.layers[0]
        .texts
        .iter()
        .find(|area| area.element == ElementId(3))
        .expect("the selected option draws");
    assert_eq!(option.color, MARK);
    assert!(option.rect.x >= left.x + left.width + 12.0);
    assert!(option.rect.x + option.rect.width <= right.x - 12.0);
    let centre = option.rect.x + option.rect.width / 2.0;
    assert!((centre - (part.x + part.width / 2.0)).abs() <= 0.5);
}

#[test]
fn left_and_right_select_the_next_option_and_stop_at_the_ends() {
    let mut app = focused_menu(1);
    assert_eq!(events_of_key(&mut app, KeyCode::Right), [change(2)]);
    assert_eq!(events_of_key(&mut app, KeyCode::Left), [change(0)]);
    assert_eq!(focused(&app), Some(3), "left and right keep the focus");

    let mut app = focused_menu(2);
    assert!(events_of_key(&mut app, KeyCode::Right).is_empty());
    let mut app = focused_menu(0);
    assert!(events_of_key(&mut app, KeyCode::Left).is_empty());
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(5), "down moves the focus");
}

#[test]
fn the_d_pad_and_the_left_stick_select_the_next_option() {
    let mut app = focused_menu(0);
    set_pad(&mut app, &[GamepadButton::DPadRight], &[]);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(1)]);
    set_pad(&mut app, &[], &[]);
    app.tick(FRAME);

    let mut app = focused_menu(1);
    set_pad(&mut app, &[], &[(GamepadAxis::LeftStickX, -0.9)]);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(0)]);
}

#[test]
fn a_click_on_an_arrow_selects_the_next_option_in_its_direction() {
    let mut app = focused_menu(1);
    let [left, right] = arrow_centres(&app);
    assert_eq!(click(&mut app, right, right), [change(2)]);
    assert_eq!(click(&mut app, left, left), [change(0)]);
    assert!(
        click(&mut app, left, right).is_empty(),
        "a press and a release on different arrows"
    );

    let label = centre_of(&app, 4);
    input(&mut app).set_mouse_ndc(label);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, true);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    assert!(events(&app).is_empty(), "a click on the label");
}

#[test]
fn a_click_on_the_place_of_a_hidden_arrow_changes_nothing() {
    let mut app = focused_menu(0);
    let [left, _] = arrow_centres(&app);
    assert!(click(&mut app, left, left).is_empty());
}

#[test]
fn the_tree_refuses_a_choice_without_options_or_with_a_wrong_selection() {
    for (props, reason) in [
        (
            choice_props(&[], 0),
            "options must have at least one option",
        ),
        (
            choice_props(&SIZES, 3),
            "selected must be the index of an option",
        ),
    ] {
        let mut tree = UiTree::new();
        tree.insert(ElementId(1), layer(LayerProps::default()))
            .unwrap();
        let error = tree
            .insert(ElementId(2), child(1, ElementProps::Choice(props)))
            .expect_err("the choice is wrong");
        assert!(error.to_string().contains(reason), "{error}");
    }
}

#[test]
fn the_contrast_report_checks_the_option_and_the_arrows_of_a_choice_as_body_text() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, choice(&SIZES, 0)),
        child(
            1,
            ElementProps::Choice(ChoiceProps {
                color: UiColor::hex(0x7A8287),
                ..choice_props(&SIZES, 0)
            }),
        ),
    ]);

    let report = tree.contrast_report();

    assert_eq!(report.len(), 1, "{report:?}");
    assert_eq!(report[0].element.0, 3);
    assert_eq!(report[0].minimum, 4.5);
}

#[test]
fn a_choice_in_a_project_font_shapes_its_options_in_that_face() {
    let exo = include_bytes!("../../tests/fonts/Exo2-Variable.ttf");
    let path = "fonts/Exo2-Regular.ttf";
    let mut fonts = UiFonts::with_fonts([(path, exo.as_slice())]).expect("Exo 2 loads");
    let mut props = choice_props(&["Low", "High"], 1);
    props.font = Some(FontPath::new(path));
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, ElementProps::Choice(props)),
    ]);
    let mut layout = UiLayout::default();
    layout.update(&tree, &UiViewport::default(), &mut fonts);
    let option = layout
        .text(ElementId(2))
        .expect("the selected option is shaped");
    let exo_id = fonts
        .system_mut()
        .db()
        .faces()
        .find(|face| face.families.iter().any(|(family, _)| family == "Exo 2"))
        .map(|face| face.id)
        .expect("the Exo 2 face");
    let faces: Vec<_> = option
        .layout_runs()
        .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.font_id))
        .collect();
    assert_eq!(faces, [exo_id; 4], "the option is not in Exo 2");
}
