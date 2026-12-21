//! Headless pictures of a known `UiDrawList`, read back pixel by pixel.

mod common;

use common::Picture;
use phi_core::World;
use phi_render::FrameDesc;
use phi_render_wgpu::HeadlessRenderer;
use phi_ui::{DrawLayer, ElementId, ShapeKind, UiColor, UiDrawList, UiRect, UiShape};

const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;

const OIL: u32 = 0xD98A4E;
const SKY: u32 = 0x4EA1D9;
const LEAF: u32 = 0x7BD94E;
const ROSE: u32 = 0xD94E9B;
const FOCUS: u32 = 0xF2C46B;
const CHALK: u32 = 0xF2EEE6;

fn shape(kind: ShapeKind, rect: UiRect, rgb: u32, corner_radius: f32) -> UiShape {
    UiShape {
        kind,
        rect,
        color: UiColor::hex(rgb),
        corner_radius,
    }
}

fn layer(id: u32, shapes: Vec<UiShape>) -> DrawLayer {
    DrawLayer {
        layer: ElementId(id),
        order: id as i32,
        bloom: false,
        graphics: shapes.into_iter().map(Into::into).collect(),
        texts: Vec::new(),
    }
}

fn render(draw_list: Option<UiDrawList>) -> Picture {
    let mut world = World::new();
    if let Some(draw_list) = draw_list {
        world.insert_resource(draw_list);
    }
    let mut renderer = HeadlessRenderer::new(WIDTH, HEIGHT).expect("headless renderer");
    Picture {
        width: WIDTH,
        pixels: renderer
            .render_to_rgba8(&FrameDesc::extract(&world), None)
            .expect("a frame"),
    }
}

/// The sRGB bytes of the colour, with one step of rounding in each channel.
fn assert_color(picture: &Picture, x: u32, y: u32, rgb: u32, what: &str) {
    let want = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
    let got = picture.rgb(x, y);
    let close = want.iter().zip(got).all(|(&w, g)| w.abs_diff(g) <= 1);
    assert!(close, "{what} at ({x}, {y}): want {want:?}, got {got:?}");
}

fn assert_unchanged(picture: &Picture, scene: &Picture, x: u32, y: u32, what: &str) {
    assert_eq!(
        picture.rgb(x, y),
        scene.rgb(x, y),
        "{what} at ({x}, {y}) changed the scene"
    );
}

#[test]
fn each_shape_kind_draws_its_srgb_colour_in_its_form() {
    let shapes = vec![
        shape(
            ShapeKind::Rect,
            UiRect::new(10.0, 10.0, 60.0, 40.0),
            OIL,
            12.0,
        ),
        shape(
            ShapeKind::Outline { width: 4.0 },
            UiRect::new(80.0, 10.0, 60.0, 40.0),
            FOCUS,
            8.0,
        ),
        shape(
            ShapeKind::Circle,
            UiRect::new(150.0, 10.0, 40.0, 40.0),
            SKY,
            0.0,
        ),
        shape(
            ShapeKind::Diamond,
            UiRect::new(200.0, 10.0, 40.0, 40.0),
            LEAF,
            0.0,
        ),
        shape(
            ShapeKind::Triangle,
            UiRect::new(250.0, 10.0, 40.0, 40.0),
            ROSE,
            0.0,
        ),
        shape(
            ShapeKind::Check,
            UiRect::new(10.0, 70.0, 60.0, 60.0),
            CHALK,
            0.0,
        ),
    ];
    let scene = render(None);
    let picture = render(Some(UiDrawList {
        layers: vec![layer(1, shapes)],
    }));

    assert_color(&picture, 40, 30, OIL, "the centre of the rounded rectangle");
    assert_unchanged(&picture, &scene, 10, 10, "the rounded corner");

    assert_color(&picture, 81, 30, FOCUS, "the left edge of the outline");
    assert_color(&picture, 110, 48, FOCUS, "the bottom edge of the outline");
    assert_unchanged(&picture, &scene, 110, 30, "the inside of the outline");

    assert_color(&picture, 170, 30, SKY, "the centre of the circle");
    assert_unchanged(&picture, &scene, 152, 12, "the corner of the circle");

    assert_color(&picture, 220, 30, LEAF, "the centre of the diamond");
    assert_color(&picture, 220, 13, LEAF, "the top point of the diamond");
    assert_unchanged(&picture, &scene, 203, 13, "the corner of the diamond");

    assert_color(&picture, 270, 40, ROSE, "the lower middle of the triangle");
    assert_unchanged(&picture, &scene, 253, 13, "the left of the triangle point");

    assert_color(&picture, 34, 113, CHALK, "the bend of the check mark");
    assert_unchanged(&picture, &scene, 13, 73, "the corner of the check mark");
}

#[test]
fn the_pass_draws_over_the_scene_and_does_not_clear_it() {
    let rect = UiRect::new(100.0, 60.0, 40.0, 40.0);
    let scene = render(None);
    let picture = render(Some(UiDrawList {
        layers: vec![layer(1, vec![shape(ShapeKind::Rect, rect, OIL, 0.0)])],
    }));

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let near_rect = (99..=141).contains(&x) && (59..=101).contains(&y);
            if !near_rect {
                assert_unchanged(&picture, &scene, x, y, "a pixel outside the shape");
            }
        }
    }
    assert_color(&picture, 120, 80, OIL, "the centre of the shape");
}

#[test]
fn a_later_layer_covers_an_earlier_layer() {
    let picture = render(Some(UiDrawList {
        layers: vec![
            layer(
                1,
                vec![shape(
                    ShapeKind::Rect,
                    UiRect::new(100.0, 80.0, 40.0, 40.0),
                    OIL,
                    0.0,
                )],
            ),
            layer(
                2,
                vec![shape(
                    ShapeKind::Rect,
                    UiRect::new(120.0, 80.0, 40.0, 40.0),
                    SKY,
                    0.0,
                )],
            ),
        ],
    }));

    assert_color(&picture, 110, 100, OIL, "the first layer alone");
    assert_color(&picture, 130, 100, SKY, "the overlap of the two layers");
}

#[test]
fn more_than_256_shapes_all_draw() {
    let cell = 8;
    let shapes: Vec<UiShape> = (0..HEIGHT / cell)
        .flat_map(|row| (0..WIDTH / cell).map(move |column| (column, row)))
        .map(|(column, row)| {
            let rect = UiRect::new(
                (column * cell + 1) as f32,
                (row * cell + 1) as f32,
                6.0,
                6.0,
            );
            shape(ShapeKind::Rect, rect, LEAF, 0.0)
        })
        .collect();
    assert!(shapes.len() > 256, "only {} shapes", shapes.len());

    let picture = render(Some(UiDrawList {
        layers: vec![layer(1, shapes.clone())],
    }));

    for (index, shape) in shapes.iter().enumerate() {
        let x = (shape.rect.x + 3.0) as u32;
        let y = (shape.rect.y + 3.0) as u32;
        assert_color(&picture, x, y, LEAF, &format!("shape {index}"));
    }
}

#[test]
fn an_outline_with_no_corner_radius_has_square_corners() {
    let rect = UiRect::new(100.0, 60.0, 40.0, 40.0);
    let outline = ShapeKind::Outline { width: 4.0 };
    let picture = render(Some(UiDrawList {
        layers: vec![layer(1, vec![shape(outline, rect, FOCUS, 0.0)])],
    }));

    assert_color(
        &picture,
        100,
        60,
        FOCUS,
        "the top-left corner of the outline",
    );
    assert_color(
        &picture,
        139,
        99,
        FOCUS,
        "the bottom-right corner of the outline",
    );
}

#[test]
fn the_arrows_of_a_choice_point_left_and_right() {
    let left = UiRect::new(100.0, 60.0, 40.0, 40.0);
    let right = UiRect::new(180.0, 60.0, 40.0, 40.0);
    let scene = render(None);
    let picture = render(Some(UiDrawList {
        layers: vec![layer(
            1,
            vec![
                shape(ShapeKind::ArrowLeft, left, CHALK, 0.0),
                shape(ShapeKind::ArrowRight, right, CHALK, 0.0),
            ],
        )],
    }));

    assert_color(&picture, 103, 80, CHALK, "the point of the left arrow");
    assert_color(&picture, 137, 63, CHALK, "the top of the left arrow base");
    assert_unchanged(
        &picture,
        &scene,
        103,
        63,
        "the top-left corner of the left arrow",
    );

    assert_color(&picture, 216, 80, CHALK, "the point of the right arrow");
    assert_color(&picture, 182, 63, CHALK, "the top of the right arrow base");
    assert_unchanged(
        &picture,
        &scene,
        216,
        63,
        "the top-right corner of the right arrow",
    );
}
