use phi_core::{App, Stage, World};
use phi_input::{GamepadAxis, GamepadButton, KeyCode, MouseButton};

use super::focus_support::{
    app_with, centre_of, events, events_of_key, focused, input, ndc_of, part_of, set_pad, tap_key,
    FRAME,
};
use super::support::{
    bar, button, child, layer, layout_of, rect_of, slider, slider_props, stretched_column, text,
    tree_of, MARK, TRACK,
};
use crate::{
    Element, ElementId, ElementProps, LayerProps, ShapeKind, SizeToken, SliderProps, UiColor,
    UiDrawList, UiEvent, UiEventKind, UiEvents, UiRect, UiTree, UiTreeError, UiValue,
};

/// A modal layer with a volume slider from 0 to 100 in steps of 10 (ID 3) and a button
/// below it (ID 5).
fn volume_menu(value: f32) -> Vec<Element> {
    vec![
        layer(LayerProps {
            modal: true,
            ..LayerProps::default()
        }),
        child(1, stretched_column()),
        child(2, slider(0.0, 100.0, 10.0, value)),
        child(3, text("Volume", SizeToken::Body)),
        child(2, button(false)),
        child(5, bar(200.0, 20.0)),
    ]
}

fn change(value: f32) -> UiEvent {
    UiEvent {
        id: ElementId(3),
        kind: UiEventKind::Change {
            value: UiValue::Number(value),
        },
    }
}

/// The modal menu gives the focus to the slider in the second frame.
fn focused_menu(value: f32) -> App {
    let mut app = app_with(volume_menu(value));
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(3));
    app
}

/// The point on the line of the thumb at this part of the track, in physical pixels.
fn track_point(app: &App, fraction: f32) -> (f32, f32) {
    let part = part_of(app, 3);
    let thumb = part.height;
    let start = part.x + thumb / 2.0;
    let length = part.width - thumb;
    (start + fraction * length, part.y + part.height / 2.0)
}

fn move_mouse(app: &mut App, (x, y): (f32, f32)) {
    let point = ndc_of(app, x, y);
    input(app).set_mouse_ndc(point);
}

#[test]
fn a_slider_puts_its_track_after_its_label_inside_its_padding() {
    let tree = tree_of(volume_menu(50.0));
    let layout = layout_of(&tree, 1920, 1080);

    let control = rect_of(&layout, 3);
    let part = layout.part(ElementId(3)).expect("the slider has a track");
    assert_eq!((part.width, part.height), (240.0, 24.0));
    assert_eq!(part.x + part.width, control.x + control.width - 10.0);
    assert_eq!(part.y + part.height / 2.0, control.y + control.height / 2.0);
}

#[test]
fn a_slider_draws_its_track_its_fill_and_its_thumb_at_its_value() {
    let tree = tree_of(volume_menu(25.0));
    let layout = layout_of(&tree, 1920, 1080);
    let part = layout.part(ElementId(3)).unwrap();

    let draw_list = UiDrawList::build(&tree, &layout, None);

    let shapes: Vec<_> = draw_list.layers[0].shapes().collect();
    let line_start = part.x + 12.0;
    let line_length = part.width - 24.0;
    let thumb_centre = line_start + 0.25 * line_length;
    let track = shapes
        .iter()
        .find(|shape| shape.color == TRACK)
        .expect("the track");
    assert_eq!(track.kind, ShapeKind::Rect);
    assert_eq!(
        track.rect,
        UiRect::new(line_start, part.y + 8.0, line_length, 8.0)
    );
    let marks: Vec<_> = shapes.iter().filter(|shape| shape.color == MARK).collect();
    assert_eq!(marks.len(), 2, "the fill and the thumb");
    assert_eq!(marks[0].kind, ShapeKind::Rect);
    assert_eq!(
        marks[0].rect,
        UiRect::new(line_start, part.y + 8.0, thumb_centre - line_start, 8.0)
    );
    assert_eq!(marks[1].kind, ShapeKind::Circle);
    assert_eq!(
        marks[1].rect,
        UiRect::new(thumb_centre - 12.0, part.y, 24.0, 24.0)
    );
}

#[test]
fn left_and_right_change_the_focused_slider_by_one_step_and_stop_at_its_ends() {
    let mut app = focused_menu(50.0);
    assert_eq!(events_of_key(&mut app, KeyCode::Right), [change(60.0)]);
    assert_eq!(events_of_key(&mut app, KeyCode::Left), [change(40.0)]);
    assert_eq!(focused(&app), Some(3), "left and right keep the focus");

    let mut app = focused_menu(100.0);
    assert!(events_of_key(&mut app, KeyCode::Right).is_empty());
    let mut app = focused_menu(5.0);
    assert_eq!(events_of_key(&mut app, KeyCode::Left), [change(0.0)]);
}

#[test]
fn up_and_down_move_the_focus_from_a_slider() {
    let mut app = focused_menu(50.0);
    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused(&app), Some(5));
    tap_key(&mut app, KeyCode::Up);
    assert_eq!(focused(&app), Some(3));
}

#[test]
fn the_d_pad_and_the_left_stick_change_the_focused_slider() {
    let mut app = focused_menu(50.0);
    set_pad(&mut app, &[GamepadButton::DPadRight], &[]);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(60.0)]);
    set_pad(&mut app, &[], &[]);
    app.tick(FRAME);

    set_pad(&mut app, &[], &[(GamepadAxis::LeftStickX, -0.9)]);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(40.0)]);
    set_pad(&mut app, &[], &[]);
    app.tick(FRAME);
    assert_eq!(focused(&app), Some(3));
}

#[test]
fn a_click_on_the_track_sets_the_value_at_the_nearest_step() {
    let mut app = focused_menu(50.0);
    let point = track_point(&app, 0.73);
    move_mouse(&mut app, point);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, true);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(70.0)]);
    input(&mut app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    assert!(events(&app).is_empty(), "the release changes nothing");
}

#[test]
fn a_drag_from_the_track_sets_the_value_also_outside_the_track() {
    let mut app = focused_menu(50.0);
    let point = track_point(&app, 0.5);
    move_mouse(&mut app, point);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, true);
    app.tick(FRAME);
    assert!(events(&app).is_empty(), "the value is already 50");

    let point = track_point(&app, 0.2);
    move_mouse(&mut app, point);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(20.0)]);
    let (_, y) = track_point(&app, 0.0);
    move_mouse(&mut app, (1900.0, y + 200.0));
    app.tick(FRAME);
    assert_eq!(events(&app), [change(100.0)], "past the end of the track");

    input(&mut app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    let point = track_point(&app, 0.0);
    move_mouse(&mut app, point);
    app.tick(FRAME);
    assert!(events(&app).is_empty(), "the drag ends at the release");
}

#[test]
fn a_click_on_the_label_of_a_slider_does_not_change_it() {
    let mut app = app_with(volume_menu(50.0));
    let label = centre_of(&app, 4);
    input(&mut app).set_mouse_ndc(label);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, true);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    assert!(events(&app).is_empty());
    assert_eq!(
        focused(&app),
        Some(3),
        "the click gives the slider the focus"
    );
}

#[test]
fn the_tree_refuses_a_slider_with_a_wrong_range_step_or_value() {
    for (props, reason) in [
        (
            slider_props(10.0, 10.0, 1.0, 10.0),
            "min must be less than max",
        ),
        (
            slider_props(0.0, 10.0, 0.0, 5.0),
            "step must be more than 0",
        ),
        (
            slider_props(0.0, 10.0, 1.0, 11.0),
            "value must be from min to max",
        ),
        (
            slider_props(0.0, f32::NAN, 1.0, 5.0),
            "must be finite numbers",
        ),
    ] {
        let mut tree = UiTree::new();
        tree.insert(ElementId(1), layer(LayerProps::default()))
            .unwrap();
        let element = child(1, ElementProps::Slider(props));
        let error = tree
            .insert(ElementId(2), element)
            .expect_err("the slider is wrong");
        assert!(
            matches!(&error, UiTreeError::InvalidProps { id, .. } if *id == ElementId(2)),
            "{error}"
        );
        assert!(error.to_string().contains(reason), "{error}");

        tree.insert(ElementId(3), child(1, slider(0.0, 10.0, 1.0, 5.0)))
            .unwrap();
        let error = tree
            .update(ElementId(3), ElementProps::Slider(props))
            .expect_err("a change to a wrong slider");
        assert!(error.to_string().contains(reason), "{error}");
    }
}

#[test]
fn the_contrast_report_checks_the_fill_of_a_slider_against_its_track_and_its_background() {
    let dim = UiColor::hex(0x4A5054);
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, slider(0.0, 1.0, 0.1, 0.5)),
        child(
            1,
            ElementProps::Slider(SliderProps {
                color: dim,
                ..slider_props(0.0, 1.0, 0.1, 0.5)
            }),
        ),
    ]);

    let report = tree.contrast_report();

    assert_eq!(report.len(), 2, "{report:?}");
    assert!(report
        .iter()
        .all(|issue| issue.element.0 == 3 && issue.minimum == 3.0));
}

#[test]
fn left_and_right_go_to_the_next_step_from_min_without_rounding_errors() {
    let tenths = slider_props(0.0, 1.0, 0.1, 0.6);
    assert_eq!(tenths.stepped(1.0), 0.7);
    let at = |value| SliderProps {
        value,
        ..slider_props(0.0, 100.0, 30.0, 0.0)
    };
    assert_eq!(at(100.0).stepped(-1.0), 90.0, "the last step before max");
    assert_eq!(at(90.0).stepped(1.0), 100.0, "max after the last step");
    assert_eq!(at(45.0).stepped(1.0), 60.0, "a value between two steps");
    assert_eq!(at(45.0).stepped(-1.0), 30.0, "a value between two steps");
}

/// Sets the value of each change event on its slider, as the scripts do in `Update`.
fn apply_changes(world: &mut World) {
    let events = world.get_resource::<UiEvents>().unwrap().events().to_vec();
    let tree = world.get_resource_mut::<UiTree>().unwrap();
    for event in events {
        let UiEventKind::Change {
            value: UiValue::Number(value),
        } = event.kind
        else {
            continue;
        };
        if let Some(ElementProps::Slider(slider)) = tree.get(event.id).map(|e| e.props.clone()) {
            let changed = ElementProps::Slider(SliderProps { value, ..slider });
            tree.update(event.id, changed)
                .expect("the new value is valid");
        }
    }
}

fn slider_value(app: &App) -> f32 {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    match &tree.get(ElementId(3)).unwrap().props {
        ElementProps::Slider(slider) => slider.value,
        _ => unreachable!("element 3 is the slider"),
    }
}

#[test]
fn a_held_key_repeats_the_steps_of_a_slider_after_0_4_s_and_then_each_0_12_s() {
    let mut app = focused_menu(0.0);
    app.add_system(Stage::Update, apply_changes);
    input(&mut app).set_key(KeyCode::Right, true);

    app.tick(FRAME);
    assert_eq!(slider_value(&app), 10.0, "the press");
    for _ in 0..24 {
        app.tick(FRAME);
    }
    assert_eq!(slider_value(&app), 20.0, "the first repeat after 0.4 s");
    for _ in 0..8 {
        app.tick(FRAME);
    }
    assert_eq!(slider_value(&app), 30.0, "the next repeat after 0.12 s");
}

#[test]
fn a_move_in_the_frame_of_the_release_sets_the_value_and_ends_the_drag() {
    let mut app = focused_menu(50.0);
    let point = track_point(&app, 0.5);
    move_mouse(&mut app, point);
    app.tick(FRAME);
    input(&mut app).set_mouse_button(MouseButton::Left, true);
    app.tick(FRAME);

    let point = track_point(&app, 0.2);
    move_mouse(&mut app, point);
    input(&mut app).set_mouse_button(MouseButton::Left, false);
    app.tick(FRAME);
    assert_eq!(events(&app), [change(20.0)]);

    let point = track_point(&app, 0.8);
    move_mouse(&mut app, point);
    app.tick(FRAME);
    assert!(events(&app).is_empty(), "the drag ended at the release");
}
