use super::support::{child, layer, layout_of, text, tree_of};
use crate::{
    Anchor, BarProps, ContainerProps, DrawLayer, ElementId, ElementProps, IconProps, IconShape,
    LayerProps, ShapeKind, SizeToken, UiColor, UiDrawList, UiRect, UiShape, UiTextArea,
};

const PANEL: UiColor = UiColor::hex(0x15191B);
const OIL: UiColor = UiColor::hex(0xD98A4E);
const TRACK: UiColor = UiColor::hex(0x3A3F42);
const LIGHT: UiColor = UiColor::hex(0xF2EEE6);

fn shape(kind: ShapeKind, rect: UiRect, color: UiColor, corner_radius: f32) -> crate::UiGraphic {
    UiShape {
        kind,
        rect,
        color,
        corner_radius,
    }
    .into()
}

fn icon(shape: IconShape) -> ElementProps {
    ElementProps::Icon(IconProps {
        shape,
        size: 20.0,
        color: LIGHT,
    })
}

#[test]
fn the_draw_list_has_the_shapes_of_each_visible_layer_in_physical_pixels_and_draw_order() {
    let tree = tree_of(vec![
        layer(LayerProps {
            order: 1,
            ..LayerProps::default()
        }),
        child(
            1,
            ElementProps::Row(ContainerProps {
                padding: 10.0,
                background: Some(PANEL),
                corner_radius: 8.0,
                ..ContainerProps::default()
            }),
        ),
        child(
            2,
            ElementProps::Bar(BarProps {
                value: 0.25,
                width: 100.0,
                height: 20.0,
                fill: OIL,
                track: TRACK,
            }),
        ),
        child(2, icon(IconShape::Diamond)),
        layer(LayerProps {
            anchor: Anchor::BottomRight,
            order: -1,
            ..LayerProps::default()
        }),
        child(5, icon(IconShape::Circle)),
        layer(LayerProps {
            visible: false,
            ..LayerProps::default()
        }),
        child(7, icon(IconShape::Square)),
    ]);
    let layout = layout_of(&tree, 3840, 2160);

    let draw_list = UiDrawList::build(&tree, &layout, None);

    assert_eq!(
        draw_list.layers,
        vec![
            DrawLayer {
                layer: ElementId(5),
                order: -1,
                bloom: false,
                graphics: vec![shape(
                    ShapeKind::Circle,
                    UiRect::new(3736.0, 2056.0, 40.0, 40.0),
                    LIGHT,
                    0.0
                )],
                texts: Vec::new(),
            },
            DrawLayer {
                layer: ElementId(1),
                order: 1,
                bloom: false,
                graphics: vec![
                    shape(
                        ShapeKind::Rect,
                        UiRect::new(64.0, 64.0, 280.0, 80.0),
                        PANEL,
                        16.0
                    ),
                    shape(
                        ShapeKind::Rect,
                        UiRect::new(84.0, 84.0, 200.0, 40.0),
                        TRACK,
                        0.0
                    ),
                    shape(
                        ShapeKind::Rect,
                        UiRect::new(84.0, 84.0, 50.0, 40.0),
                        OIL,
                        0.0
                    ),
                    shape(
                        ShapeKind::Diamond,
                        UiRect::new(284.0, 84.0, 40.0, 40.0),
                        LIGHT,
                        0.0
                    ),
                ],
                texts: Vec::new(),
            },
        ]
    );
}

fn fill_width(value: f32) -> f32 {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Bar(BarProps {
                value,
                width: 100.0,
                height: 20.0,
                fill: OIL,
                track: TRACK,
            }),
        ),
    ]);
    let layout = layout_of(&tree, 1920, 1080);
    let draw_list = UiDrawList::build(&tree, &layout, None);
    let width = draw_list.layers[0].shapes().nth(1).unwrap().rect.width;
    width
}

#[test]
fn a_bar_fills_whole_pixels_and_shows_no_fill_for_a_value_that_is_not_a_number() {
    assert_eq!(fill_width(1.0 / 3.0), 33.0);
    assert_eq!(fill_width(2.0), 100.0);
    assert_eq!(fill_width(f32::NAN), 0.0);
}

#[test]
fn the_draw_list_has_the_text_area_of_each_text_element_with_its_shaped_text() {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, text("Night 1 of 3", SizeToken::Body)),
    ]);
    let layout = layout_of(&tree, 1920, 1080);

    let draw_list = UiDrawList::build(&tree, &layout, None);

    let rect = layout.rect(ElementId(2)).expect("the text has a layout");
    assert_eq!(
        draw_list.layers[0].texts,
        vec![UiTextArea {
            element: ElementId(2),
            rect,
            color: LIGHT,
            outline: None,
            emissive: 1.0,
        }]
    );
    let shaped = layout
        .text(ElementId(2))
        .expect("the layout keeps the text");
    assert_eq!(shaped.layout_runs().count(), 1);
}

#[test]
fn an_image_keeps_its_box_source_and_place_in_the_graphic_order() {
    use crate::{ImageProps, UiGraphic, UiImage};
    use phi_scene::{RenderTextureSize, RenderTextures, TextureLink};

    let textures =
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(64, 32))].into())
            .unwrap();
    let source = TextureLink::Render(textures.get("map").unwrap().0);
    let tint = UiColor::hex(0xABCDEF);
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Row(ContainerProps {
                padding: 10.0,
                background: Some(PANEL),
                ..Default::default()
            }),
        ),
        child(
            2,
            ElementProps::Image(ImageProps {
                source,
                width: 80.0,
                height: 40.0,
                tint,
            }),
        ),
        child(2, icon(IconShape::Circle)),
    ]);
    let layout = layout_of(&tree, 3840, 2160);
    let list = UiDrawList::build(&tree, &layout, None);
    let graphics = &list.layers[0].graphics;
    assert_eq!(graphics.len(), 3);
    assert!(matches!(graphics[0], UiGraphic::Shape(_)));
    assert_eq!(
        graphics[1],
        UiGraphic::Image(UiImage {
            source,
            rect: UiRect::new(84.0, 84.0, 160.0, 80.0),
            tint,
        })
    );
    assert!(matches!(graphics[2], UiGraphic::Shape(_)));
}

#[test]
fn a_text_area_has_the_outline_of_its_text_in_physical_pixels_with_the_text_scale() {
    let ink = UiColor::hex(0x15_191b);
    let mut outlined = text("GAME OVER", SizeToken::Title);
    if let ElementProps::Text(props) = &mut outlined {
        props.outline = Some(crate::TextOutline {
            width: 4.0,
            color: ink,
        });
    }
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, outlined),
        child(1, text("Night 1", SizeToken::Body)),
    ]);
    // Two physical pixels for each UI unit, and the largest text scale.
    let mut viewport = crate::UiViewport::new(3840, 2160, 1.0);
    viewport.set_text_scale(2.0).unwrap();
    let mut layout = crate::UiLayout::default();
    layout.update(&tree, &viewport, &mut crate::UiFonts::new());

    let draw_list = UiDrawList::build(&tree, &layout, None);

    let outlines: Vec<_> = draw_list.layers[0]
        .texts
        .iter()
        .map(|area| area.outline)
        .collect();
    assert_eq!(
        outlines,
        [
            Some(crate::AreaOutline {
                width: 16.0,
                color: ink,
            }),
            None,
        ]
    );
}
