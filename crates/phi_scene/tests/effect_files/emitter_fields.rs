//! Each emitter field and its default, and each value form.

use phi_core::{Color, Vec3};
use phi_scene::{
    EmissionShape, ImageFilter, ImagePath, LifeValue, ParticleBlend, ParticleCurve,
    ParticleDrawKind, ParticleGradient, ParticleRange, ParticleShape, ParticleSpace,
};
use serde_json::json;

use crate::{effect_error, load_emitter, SPARKS};

#[test]
fn an_emitter_with_only_a_name_and_a_lifetime_gets_each_hldd_default() {
    let emitter = load_emitter(json!({}));
    assert_eq!(emitter.name, "sparks");
    assert!(emitter.emitting);
    assert_eq!(emitter.max, 256);
    assert_eq!(emitter.rate, 0.0);
    assert_eq!(emitter.rate_per_unit, 0.0);
    assert!(emitter.bursts.is_empty());
    assert_eq!(emitter.duration, None);
    assert!(!emitter.looping);
    assert_eq!(emitter.prewarm, 0.0);
    assert_eq!(emitter.lifetime, ParticleRange::new(1.0, 1.0));
    assert_eq!(emitter.emission_shape, EmissionShape::Point);
    assert_eq!(emitter.axis, Vec3::Z);
    assert_eq!(emitter.direction, Vec3::Y);
    assert_eq!(emitter.spread_degrees, 0.0);
    assert_eq!(emitter.speed, ParticleRange::new(0.0, 0.0));
    assert_eq!(emitter.inherit_velocity, 0.0);
    assert_eq!(emitter.gravity, Vec3::ZERO);
    assert_eq!(emitter.drag, 0.0);
    assert_eq!(emitter.radial_acceleration, 0.0);
    assert_eq!(emitter.tangential_acceleration, 0.0);
    assert_eq!(emitter.size, LifeValue::constant(0.1));
    assert_eq!(emitter.rotation_degrees, ParticleRange::new(0.0, 0.0));
    assert_eq!(emitter.spin_degrees, LifeValue::constant(0.0));
    assert_eq!(emitter.color, ParticleGradient::constant(Color::WHITE));
    assert_eq!(emitter.alpha, None);
    assert_eq!(emitter.emissive, 1.0);
    assert_eq!(emitter.draw, ParticleDrawKind::Billboard);
    assert_eq!(emitter.image, None);
    assert_eq!(emitter.shape(), Some(ParticleShape::Circle));
    assert_eq!(emitter.filter(), ImageFilter::Smooth);
    assert_eq!(emitter.flipbook, None);
    assert_eq!(emitter.blend, ParticleBlend::Alpha);
    assert_eq!(emitter.space, ParticleSpace::Local);
    assert_eq!(emitter.soft_distance, 0.0);
}

#[test]
fn an_emitter_keeps_each_given_field() {
    let emitter = load_emitter(json!({
        "emitting": false, "max": 64, "rate": 20, "rate_per_unit": 4,
        "bursts": [{ "time": 0.5, "count": 8 }], "duration": 2, "loop": true, "prewarm": 1,
        "lifetime": [0.5, 1.5], "axis": [1, 0, 0], "direction": [0, 0, 1], "spread_degrees": 45,
        "speed": [2, 3], "inherit_velocity": 0.5, "space": "world", "gravity": [0, -9.8, 0],
        "drag": 0.5, "radial_acceleration": 1, "tangential_acceleration": -1,
        "rotation_degrees": [0, 90], "emissive": 4, "blend": "add", "soft_distance": 0.25,
        "image": "assets/images/smoke.png", "filter": "pixelated",
    }));
    assert!(!emitter.emitting);
    assert_eq!(emitter.max, 64);
    assert_eq!((emitter.rate, emitter.rate_per_unit), (20.0, 4.0));
    assert_eq!((emitter.bursts[0].time, emitter.bursts[0].count), (0.5, 8));
    assert_eq!(emitter.duration, Some(2.0));
    assert!(emitter.looping);
    assert_eq!(emitter.prewarm, 1.0);
    assert_eq!(emitter.lifetime, ParticleRange::new(0.5, 1.5));
    assert_eq!((emitter.axis, emitter.direction), (Vec3::X, Vec3::Z));
    assert_eq!(emitter.spread_degrees, 45.0);
    assert_eq!(emitter.speed, ParticleRange::new(2.0, 3.0));
    assert_eq!(emitter.inherit_velocity, 0.5);
    assert_eq!(emitter.space, ParticleSpace::World);
    assert_eq!(emitter.gravity, Vec3::new(0.0, -9.8, 0.0));
    assert_eq!(emitter.drag, 0.5);
    assert_eq!(
        (emitter.radial_acceleration, emitter.tangential_acceleration),
        (1.0, -1.0)
    );
    assert_eq!(emitter.rotation_degrees, ParticleRange::new(0.0, 90.0));
    assert_eq!(emitter.emissive, 4.0);
    assert_eq!(emitter.blend, ParticleBlend::Add);
    assert_eq!(emitter.soft_distance, 0.25);
    assert_eq!(
        emitter.image,
        Some(ImagePath::new("assets/images/smoke.png").unwrap())
    );
    assert_eq!(emitter.shape(), None);
    assert_eq!(emitter.filter(), ImageFilter::Pixelated);
}

#[test]
fn a_range_is_one_number_or_min_and_max() {
    assert_eq!(
        load_emitter(json!({ "speed": 2 })).speed,
        ParticleRange::new(2.0, 2.0)
    );
    assert_eq!(
        load_emitter(json!({ "speed": [1, 3] })).speed,
        ParticleRange::new(1.0, 3.0)
    );
}

#[test]
fn a_curve_is_a_list_of_time_and_value_keys() {
    let emitter = load_emitter(json!({ "alpha": [[0, 1], [0.5, 0.8], [1, 0]] }));
    assert_eq!(
        emitter.alpha,
        Some(ParticleCurve::new(vec![(0.0, 1.0), (0.5, 0.8), (1.0, 0.0)]))
    );
}

#[test]
fn a_life_value_is_a_range_or_a_start_and_a_curve() {
    assert_eq!(
        load_emitter(json!({ "size": [0.1, 0.2] })).size,
        LifeValue::new(ParticleRange::new(0.1, 0.2), None)
    );
    assert_eq!(
        load_emitter(json!({ "size": { "start": 0.2, "curve": [[0, 1], [1, 0]] } })).size,
        LifeValue::new(
            ParticleRange::new(0.2, 0.2),
            Some(ParticleCurve::new(vec![(0.0, 1.0), (1.0, 0.0)]))
        )
    );
}

#[test]
fn a_gradient_is_one_colour_or_a_list_of_time_and_colour_keys() {
    assert_eq!(
        load_emitter(json!({ "color": [4, 2, 1, 1] })).color,
        ParticleGradient::constant(Color::rgba(4.0, 2.0, 1.0, 1.0))
    );
    assert_eq!(
        load_emitter(json!({ "color": [[0, [1, 1, 1, 1]], [1, [1, 0, 0, 0]]] })).color,
        ParticleGradient::new(vec![
            (0.0, Color::WHITE),
            (1.0, Color::rgba(1.0, 0.0, 0.0, 0.0))
        ])
    );
}

#[test]
fn a_two_dimensional_vector_has_a_z_of_zero() {
    let emitter = load_emitter(json!({ "gravity": [0, -4], "direction": [1, 1, 0] }));
    assert_eq!(emitter.gravity, Vec3::new(0.0, -4.0, 0.0));
    assert_eq!(emitter.direction, Vec3::new(1.0, 1.0, 0.0));
}

#[test]
fn each_emission_shape_reads_its_fields() {
    for (shape, expected) in [
        (json!({ "kind": "point" }), EmissionShape::Point),
        (
            json!({ "kind": "sphere", "radius": 2 }),
            EmissionShape::Sphere { radius: 2.0 },
        ),
        (
            json!({ "kind": "sphere_surface", "radius": 2 }),
            EmissionShape::SphereSurface { radius: 2.0 },
        ),
        (
            json!({ "kind": "box", "extents": [1, 2, 3] }),
            EmissionShape::Box {
                extents: Vec3::new(1.0, 2.0, 3.0),
            },
        ),
        (
            json!({ "kind": "box", "extents": [1, 2] }),
            EmissionShape::Box {
                extents: Vec3::new(1.0, 2.0, 0.0),
            },
        ),
        (
            json!({ "kind": "ring", "radius": 2, "thickness": 0.5 }),
            EmissionShape::Ring {
                radius: 2.0,
                thickness: 0.5,
            },
        ),
    ] {
        assert_eq!(
            load_emitter(json!({ "emission_shape": shape })).emission_shape,
            expected
        );
    }
}

#[test]
fn each_draw_kind_reads_and_a_streak_stretches_by_one() {
    for (draw, expected) in [
        (json!({ "kind": "billboard" }), ParticleDrawKind::Billboard),
        (
            json!({ "kind": "velocity" }),
            ParticleDrawKind::Velocity { stretch: 1.0 },
        ),
        (
            json!({ "kind": "velocity", "stretch": 0.5 }),
            ParticleDrawKind::Velocity { stretch: 0.5 },
        ),
        (json!({ "kind": "flat" }), ParticleDrawKind::Flat),
        (json!({ "kind": "ribbon" }), ParticleDrawKind::Ribbon),
    ] {
        assert_eq!(load_emitter(json!({ "draw": draw })).draw, expected);
    }
}

#[test]
fn each_drawn_shape_reads() {
    for (name, shape) in [
        ("quad", ParticleShape::Quad),
        ("circle", ParticleShape::Circle),
        ("ring", ParticleShape::Ring),
        ("diamond", ParticleShape::Diamond),
        ("triangle", ParticleShape::Triangle),
    ] {
        assert_eq!(load_emitter(json!({ "shape": name })).shape(), Some(shape));
    }
}

#[test]
fn a_flipbook_plays_all_frames_once_from_the_first_frame_by_default() {
    let emitter = load_emitter(json!({
        "image": "assets/images/smoke.png", "flipbook": { "columns": 4, "rows": 2 },
    }));
    let flipbook = emitter.flipbook.unwrap();
    assert_eq!((flipbook.columns, flipbook.rows), (4, 2));
    assert_eq!(flipbook.frames(), 8);
    assert_eq!(flipbook.fps, None);
    assert_eq!(flipbook.start_frame, 0);
    assert!(!flipbook.random_start);
}

#[test]
fn a_flipbook_keeps_each_given_field() {
    let emitter = load_emitter(json!({
        "image": "assets/images/smoke.png",
        "flipbook": {
            "columns": 4, "rows": 2, "frames": 6, "fps": 12, "start_frame": 2,
            "random_start": true,
        },
    }));
    let flipbook = emitter.flipbook.unwrap();
    assert_eq!(flipbook.frames(), 6);
    assert_eq!(flipbook.fps, Some(12.0));
    assert_eq!(flipbook.start_frame, 2);
    assert!(flipbook.random_start);
}

#[test]
fn a_lifetime_of_the_wrong_form_names_the_form_with_an_example() {
    let file = json!({ "emitters": [
        { "name": "puffs", "lifetime": 1 },
        { "name": "smoke", "lifetime": "long" },
    ] });
    assert_eq!(
        effect_error("assets/effects/smoke.vfx", &file),
        "assets/effects/smoke.vfx: the file is not a valid Effect: emitters[1].lifetime: needs a number or [min, max], such as [1.5, 2.5]."
    );
}

#[test]
fn each_value_form_of_the_wrong_form_names_the_form() {
    for (field, value, message) in [
        (
            "speed",
            json!([1, 2, 3]),
            "speed: needs a number or [min, max], such as [1.5, 2.5].",
        ),
        (
            "alpha",
            json!([1, 0]),
            "alpha: needs a list of [t, value] keys, such as [[0, 1], [1, 0]].",
        ),
        (
            "size",
            json!({ "start": 1 }),
            r#"size: needs a number, [min, max] or {"start": range, "curve": curve}, such as {"start": 0.2, "curve": [[0, 1], [1, 0]]}."#,
        ),
        (
            "color",
            json!([1, 1, 1]),
            "color: needs a colour [r, g, b, a] or a list of [t, colour] keys, such as [[0, [1, 1, 1, 1]], [1, [1, 1, 1, 0]]].",
        ),
        (
            "gravity",
            json!([0]),
            "gravity: needs [x, y, z] or [x, y], such as [0, -9.8, 0].",
        ),
    ] {
        let mut emitter = json!({ "name": "sparks", "lifetime": 1 });
        emitter[field] = value;
        assert_eq!(
            effect_error(SPARKS, &json!({ "emitters": [emitter] })),
            format!("{SPARKS}: the file is not a valid Effect: emitters[0].{message}")
        );
    }
}
