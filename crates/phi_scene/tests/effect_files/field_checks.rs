//! Each check of the Particles HLDD refuses a bad value with the JSON path of the value.

use serde_json::{json, Value};

use crate::{effect_error, load_effect, SPARKS};

fn emitter_error(fields: Value) -> String {
    let mut emitter = json!({ "name": "sparks", "lifetime": 1 });
    emitter
        .as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    effect_error(SPARKS, &json!({ "emitters": [emitter] }))
}

fn emitters(count: usize) -> Value {
    let emitters: Vec<Value> = (0..count)
        .map(|index| json!({ "name": format!("sparks{index}"), "lifetime": 1 }))
        .collect();
    json!({ "emitters": emitters })
}

#[test]
fn a_value_out_of_range_gives_the_range_and_the_value() {
    assert_eq!(
        emitter_error(json!({ "spread_degrees": 200 })),
        "assets/effects/rift-sparks.vfx: the file is not a valid Effect: emitters[0].spread_degrees: needs a value from 0 to 180. It got 200."
    );
}

#[test]
fn an_image_with_a_shape_is_an_error() {
    let file = json!({ "emitters": [{
        "name": "smoke", "lifetime": 1, "image": "assets/images/smoke.png", "shape": "quad",
    }] });
    assert_eq!(
        effect_error("assets/effects/smoke.vfx", &file),
        "assets/effects/smoke.vfx: the file is not a valid Effect: emitters[0]: give image or shape, not both."
    );
}

#[test]
fn an_effect_has_one_to_sixteen_emitters() {
    assert_eq!(
        load_effect(SPARKS, &emitters(1)).unwrap().emitters().len(),
        1
    );
    assert_eq!(
        load_effect(SPARKS, &emitters(16)).unwrap().emitters().len(),
        16
    );
    for count in [0, 17] {
        assert_eq!(
            effect_error(SPARKS, &emitters(count)),
            format!("{SPARKS}: the file is not a valid Effect: emitters: needs 1 to 16 emitters. It got {count}.")
        );
    }
}

#[test]
fn two_emitters_with_one_name_are_an_error() {
    let file = json!({ "emitters": [
        { "name": "sparks", "lifetime": 1 },
        { "name": "smoke", "lifetime": 1 },
        { "name": "sparks", "lifetime": 2 },
    ] });
    assert_eq!(
        effect_error(SPARKS, &file),
        format!(
            r#"{SPARKS}: the file is not a valid Effect: emitters[2].name: emitters[0] has the name "sparks" too. Give each emitter a different name."#
        )
    );
}

#[test]
fn an_emitter_name_starts_with_a_letter() {
    for name in ["1st", "", "two words", "spark.s"] {
        assert_eq!(
            emitter_error(json!({ "name": name })),
            format!(
                r#"{SPARKS}: the file is not a valid Effect: emitters[0].name: needs a letter, then letters, digits, "_" or "-". It got "{name}"."#
            )
        );
    }
    for name in ["s", "Sparks_2", "rift-sparks"] {
        assert_eq!(
            load_effect(
                SPARKS,
                &json!({ "emitters": [{ "name": name, "lifetime": 1 }] })
            )
            .unwrap()
            .emitters()[0]
                .name,
            name
        );
    }
}

#[test]
fn each_emitter_check_refuses_a_bad_value() {
    let image = "assets/images/smoke.png";
    for (fields, path, message) in [
        (
            json!({ "max": 0 }),
            "max",
            "needs a value from 1 to 16384. It got 0.",
        ),
        (
            json!({ "max": 16385 }),
            "max",
            "needs a value from 1 to 16384. It got 16385.",
        ),
        (
            json!({ "rate": -4 }),
            "rate",
            "needs a value of 0 or more. It got -4.",
        ),
        (
            json!({ "rate_per_unit": -1 }),
            "rate_per_unit",
            "needs a value of 0 or more. It got -1.",
        ),
        (
            json!({ "bursts": [{ "time": 0, "count": 1 }, { "time": -1, "count": 1 }] }),
            "bursts[1].time",
            "needs a value of 0 or more. It got -1.",
        ),
        (
            json!({ "duration": 1, "bursts": [{ "time": 0.5, "count": 1 }, { "time": 1, "count": 1 }] }),
            "bursts[1].time",
            "needs a value less than the duration, 1. It got 1.",
        ),
        (
            json!({ "bursts": [{ "time": 0, "count": 0 }] }),
            "bursts[0].count",
            "needs a value from 1 to 256. It got 0.",
        ),
        (
            json!({ "max": 8, "bursts": [{ "time": 0, "count": 9 }] }),
            "bursts[0].count",
            "needs a value from 1 to 8. It got 9.",
        ),
        (
            json!({ "duration": 0 }),
            "duration",
            "needs a value more than 0. It got 0.",
        ),
        (json!({ "loop": true }), "loop", "needs a duration."),
        (
            json!({ "prewarm": 11 }),
            "prewarm",
            "needs a value from 0 to 10. It got 11.",
        ),
        (
            json!({ "lifetime": 0 }),
            "lifetime",
            "needs a value more than 0. It got 0.",
        ),
        (
            json!({ "lifetime": [2, 1] }),
            "lifetime",
            "needs a min that is not more than the max. It got [2, 1].",
        ),
        (
            json!({ "axis": [0, 0, 0] }),
            "axis",
            "needs a vector that is not zero.",
        ),
        (
            json!({ "direction": [0, 0] }),
            "direction",
            "needs a vector that is not zero.",
        ),
        (
            json!({ "spread_degrees": -1 }),
            "spread_degrees",
            "needs a value from 0 to 180. It got -1.",
        ),
        (
            json!({ "speed": [-1, 2] }),
            "speed",
            "needs a value of 0 or more. It got -1.",
        ),
        (
            json!({ "inherit_velocity": 2, "space": "world" }),
            "inherit_velocity",
            "needs a value from 0 to 1. It got 2.",
        ),
        (
            json!({ "inherit_velocity": 0.5 }),
            "inherit_velocity",
            r#"needs space "world"."#,
        ),
        (
            json!({ "drag": -1 }),
            "drag",
            "needs a value of 0 or more. It got -1.",
        ),
        (
            json!({ "size": 0 }),
            "size",
            "needs a value more than 0. It got 0.",
        ),
        (
            json!({ "size": { "start": [0.2, 0.1], "curve": [[0, 1]] } }),
            "size",
            "needs a min that is not more than the max. It got [0.2, 0.1].",
        ),
        (
            json!({ "rotation_degrees": [90, 0] }),
            "rotation_degrees",
            "needs a min that is not more than the max. It got [90, 0].",
        ),
        (
            json!({ "spin_degrees": { "start": 90, "curve": [[0, 1], [1.5, 0]] } }),
            "spin_degrees.curve[1]",
            "needs a t from 0 to 1. It got 1.5.",
        ),
        (
            json!({ "spin_degrees": { "start": 90, "curve": [] } }),
            "spin_degrees.curve",
            "needs 1 key or more.",
        ),
        (
            json!({ "alpha": [[0.5, 1], [0.2, 0]] }),
            "alpha[1]",
            "needs keys in the order of t. It got 0.2 after 0.5.",
        ),
        (
            json!({ "alpha": [[0, 1], [1, 2]] }),
            "alpha[1]",
            "needs a value from 0 to 1. It got 2.",
        ),
        (
            json!({ "color": [1, 1, 1, 2] }),
            "color",
            "needs an alpha from 0 to 1. It got 2.",
        ),
        (
            json!({ "color": [-1, 1, 1, 1] }),
            "color",
            "needs colour values of 0 or more. It got -1.",
        ),
        (json!({ "color": [] }), "color", "needs 1 key or more."),
        (
            json!({ "color": [[0, [1, 1, 1, 1]], [2, [1, 1, 1, 1]]] }),
            "color",
            "needs a t from 0 to 1. It got 2.",
        ),
        (
            json!({ "color": [[1, [1, 1, 1, 1]], [0, [1, 1, 1, 1]]] }),
            "color",
            "needs keys in the order of t. It got 0 after 1.",
        ),
        (
            json!({ "emissive": -1 }),
            "emissive",
            "needs a value of 0 or more. It got -1.",
        ),
        (
            json!({ "draw": { "kind": "velocity", "stretch": 0 } }),
            "draw.stretch",
            "needs a value more than 0. It got 0.",
        ),
        (
            json!({ "soft_distance": -1 }),
            "soft_distance",
            "needs a value of 0 or more. It got -1.",
        ),
    ] {
        assert_eq!(
            emitter_error(fields.clone()),
            format!("{SPARKS}: the file is not a valid Effect: emitters[0].{path}: {message}"),
            "{fields}"
        );
    }
    for (fields, message) in [
        (
            json!({ "filter": "pixelated" }),
            "give filter only with image.",
        ),
        (
            json!({ "flipbook": { "columns": 2, "rows": 2 } }),
            "give flipbook only with image.",
        ),
        (
            json!({ "image": image, "shape": "circle" }),
            "give image or shape, not both.",
        ),
    ] {
        assert_eq!(
            emitter_error(fields.clone()),
            format!("{SPARKS}: the file is not a valid Effect: emitters[0]: {message}"),
            "{fields}"
        );
    }
}

#[test]
fn each_emission_shape_check_refuses_a_bad_value() {
    for (shape, path, message) in [
        (
            json!({ "kind": "sphere", "radius": -1 }),
            "radius",
            "needs a value of 0 or more. It got -1.",
        ),
        (
            json!({ "kind": "sphere_surface", "radius": -1 }),
            "radius",
            "needs a value of 0 or more. It got -1.",
        ),
        (
            json!({ "kind": "box", "extents": [1, -1, 0] }),
            "extents",
            "needs values of 0 or more. It got [1, -1, 0].",
        ),
        (
            json!({ "kind": "ring", "radius": -1, "thickness": 0 }),
            "radius",
            "needs a value of 0 or more. It got -1.",
        ),
        (
            json!({ "kind": "ring", "radius": 1, "thickness": 2 }),
            "thickness",
            "needs a value from 0 to 1. It got 2.",
        ),
    ] {
        assert_eq!(
            emitter_error(json!({ "emission_shape": shape })),
            format!("{SPARKS}: the file is not a valid Effect: emitters[0].emission_shape.{path}: {message}"),
            "{shape}"
        );
    }
}

#[test]
fn an_unknown_emission_shape_or_draw_field_is_an_error() {
    assert_eq!(
        emitter_error(json!({ "emission_shape": { "kind": "sphere", "radus": 1 } })),
        format!(
            r#"{SPARKS}: the file is not a valid Effect: emitters[0].emission_shape: unknown field "radus". Did you mean "radius"?"#
        )
    );
    assert_eq!(
        emitter_error(json!({ "draw": { "kind": "billboard", "stretch": 2 } })),
        format!(
            r#"{SPARKS}: the file is not a valid Effect: emitters[0].draw: unknown field "stretch". Remove it."#
        )
    );
}

#[test]
fn each_flipbook_check_refuses_a_bad_value() {
    for (flipbook, path, message) in [
        (
            json!({ "columns": 0, "rows": 2 }),
            "columns",
            "needs a value of 1 or more. It got 0.",
        ),
        (
            json!({ "columns": 2, "rows": 0 }),
            "rows",
            "needs a value of 1 or more. It got 0.",
        ),
        (
            json!({ "columns": 4, "rows": 2, "frames": 0 }),
            "frames",
            "needs a value from 1 to 8. It got 0.",
        ),
        (
            json!({ "columns": 4, "rows": 2, "frames": 9 }),
            "frames",
            "needs a value from 1 to 8. It got 9.",
        ),
        (
            json!({ "columns": 4, "rows": 2, "fps": 0 }),
            "fps",
            "needs a value more than 0. It got 0.",
        ),
        (
            json!({ "columns": 4, "rows": 2, "fps": 2000 }),
            "fps",
            "needs a value of 1000 or less. It got 2000.",
        ),
        (
            json!({ "columns": 4, "rows": 2, "frames": 6, "start_frame": 6 }),
            "start_frame",
            "needs a value from 0 to 5. It got 6.",
        ),
    ] {
        assert_eq!(
            emitter_error(json!({ "image": "assets/images/smoke.png", "flipbook": flipbook })),
            format!(
                "{SPARKS}: the file is not a valid Effect: emitters[0].flipbook.{path}: {message}"
            ),
            "{flipbook}"
        );
    }
}

#[test]
fn a_number_too_large_for_f32_is_an_error() {
    for (fields, path, got) in [
        (json!({ "lifetime": 1e39 }), "lifetime", "1e39"),
        (json!({ "gravity": [1e39, 0, 0] }), "gravity[0]", "1e39"),
        (
            json!({ "radial_acceleration": -1e39 }),
            "radial_acceleration",
            "-1e39",
        ),
        (
            json!({ "color": [[0, [1, 1, 1e39, 1]]] }),
            "color[0][1][2]",
            "1e39",
        ),
    ] {
        assert_eq!(
            emitter_error(fields.clone()),
            format!(
                "{SPARKS}: the file is not a valid Effect: emitters[0].{path}: needs a number from -3.4e38 to 3.4e38. It got {got}."
            ),
            "{fields}"
        );
    }
}

#[test]
fn an_unknown_field_with_the_name_of_its_object_keeps_the_object_path() {
    assert_eq!(
        emitter_error(json!({ "emission_shape": { "kind": "point", "emission_shape": 1 } })),
        format!(
            r#"{SPARKS}: the file is not a valid Effect: emitters[0].emission_shape: unknown field "emission_shape". Remove it."#
        )
    );
}
