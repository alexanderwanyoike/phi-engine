//! Scripts select the project font of a text and of the label and options of a control.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use phi_core::App;
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use phi_ui::{
    Element, ElementId, ElementProps, FontPath, LayerProps, OwnerId, TextProps, TextSize, UiColor,
    UiFonts, UiLayout, UiTree,
};
use serde_json::json;

const DT: f32 = 1.0 / 60.0;
const EXO: &str = "fonts/Exo2-Regular.ttf";

/// The game with one entity that has the script `component`, and Exo 2 (SIL OFL 1.1) in
/// `[ui] fonts`.
fn start(component: &str) -> App {
    start_with(component, &json!({}))
}

fn start_with(component: &str, props: &serde_json::Value) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_fonts/scripts/index.ts");
    let exo = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../phi_ui/tests/fonts/Exo2-Variable.ttf"),
    )
    .unwrap();
    let scene = json!({
        "version": 22,
        "entities": [{
            "name": "Hud",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    });
    let mut app = LoadedProject::from_sources(
        &format!("[project]\nname = 'Script fonts'\n[ui]\nfonts = [\"{EXO}\"]\n"),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::from([(EXO.to_owned(), exo)]),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    app.startup();
    for _ in 0..3 {
        app.tick(DT);
    }
    app
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

/// The text elements of the tree in tree order, with their content and font.
fn texts(app: &App) -> Vec<(ElementId, String, Option<FontPath>)> {
    fn walk(tree: &UiTree, id: ElementId, found: &mut Vec<(ElementId, String, Option<FontPath>)>) {
        if let Some(ElementProps::Text(text)) = tree.get(id).map(|element| &element.props) {
            found.push((id, text.content.clone(), text.font.clone()));
        }
        for &child in tree.children(id) {
            walk(tree, child, found);
        }
    }
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let mut found = Vec::new();
    for (layer, _) in tree.layers() {
        walk(tree, layer, &mut found);
    }
    found
}

/// The families of the faces that shape the text of an element.
fn shaped_families(app: &mut App, id: ElementId) -> Vec<String> {
    let buffer = app
        .world
        .get_resource::<UiLayout>()
        .unwrap()
        .text(id)
        .cloned()
        .expect("the text is shaped");
    let fonts = app.world.get_resource_mut::<UiFonts>().unwrap();
    let db = fonts.system_mut().db();
    let mut families: Vec<String> = buffer
        .layout_runs()
        .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.font_id))
        .filter_map(|id| db.face(id).map(|face| face.families[0].0.clone()))
        .collect();
    families.dedup();
    families
}

#[test]
fn a_script_text_in_a_project_font_uses_that_face_in_the_layout() {
    let mut app = start("NightNumber");
    assert_eq!(script_error(&app), None);

    let texts = texts(&app);
    assert_eq!(
        texts
            .iter()
            .map(|(_, text, font)| (text.as_str(), font.clone()))
            .collect::<Vec<_>>(),
        [("Night 1", Some(FontPath::new(EXO)))]
    );
    assert_eq!(shaped_families(&mut app, texts[0].0), ["Exo 2"]);
}

#[test]
fn theme_font_gives_the_font_of_texts_button_labels_and_choice_options() {
    let app = start("ThemedMenu");
    assert_eq!(script_error(&app), None);

    let exo = Some(FontPath::new(EXO));
    let texts: Vec<_> = texts(&app)
        .into_iter()
        .map(|(_, text, font)| (text, font))
        .collect();
    assert_eq!(
        texts,
        [
            ("Paused".to_owned(), exo.clone()),
            ("v1.2".to_owned(), None),
            ("Resume".to_owned(), exo.clone()),
            ("Text size".to_owned(), exo.clone()),
        ]
    );
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let choice_fonts: Vec<_> = tree
        .layers()
        .flat_map(|(layer, _)| tree.children(layer).to_vec())
        .flat_map(|column| tree.children(column).to_vec())
        .filter_map(|id| match &tree.get(id)?.props {
            ElementProps::Choice(choice) => Some(choice.font.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(choice_fonts, [exo]);
}

/// The fonts of the text elements and of the choices, in tree order.
fn fonts(app: &App) -> (Vec<Option<FontPath>>, Vec<Option<FontPath>>) {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let choices = tree
        .layers()
        .flat_map(|(layer, _)| tree.children(layer).to_vec())
        .flat_map(|column| tree.children(column).to_vec())
        .filter_map(|id| match &tree.get(id)?.props {
            ElementProps::Choice(choice) => Some(choice.font.clone()),
            _ => None,
        })
        .collect();
    let labels = texts(app).into_iter().map(|(_, _, font)| font).collect();
    (labels, choices)
}

#[test]
fn the_font_option_and_property_of_controls_set_the_font_of_their_label() {
    let mut app = start("ControlFonts");
    assert_eq!(script_error(&app), None);
    let exo = Some(FontPath::new(EXO));
    assert_eq!(fonts(&app), (vec![exo.clone(); 4], vec![exo]));

    // start() runs three updates, and the fifth one sets the fonts to null.
    for _ in 0..2 {
        app.tick(DT);
    }
    assert_eq!(script_error(&app), None);
    assert_eq!(fonts(&app), (vec![None; 4], vec![None]));
}

#[test]
fn a_wrong_size_or_font_is_a_range_error_where_the_script_sets_it() {
    for (value, expected) in [
        (
            "size",
            "RangeError: Text.size needs a letter height from 18 to 160 UI units, such as 24. It \
             got 12.",
        ),
        (
            "font",
            "RangeError: Text.font needs a .ttf or .otf path from [ui] fonts, such as \
             fonts/Bangers-Regular.ttf. It got \"Bangers\".",
        ),
    ] {
        let app = start_with("WrongText", &json!({ "value": value }));
        let error = script_error(&app).expect("the value gives a script error");
        assert!(error.contains(expected), "{value}: {error}");
        assert!(error.contains("at onStart"), "{value}: {error}");
    }
}

#[test]
fn the_sdk_and_the_tree_take_the_same_letter_heights() {
    for (height, valid) in [(17.9, false), (18.0, true), (160.0, true), (160.1, false)] {
        let app = start_with("SizedText", &json!({ "size": height }));
        let sdk = script_error(&app);
        assert_eq!(sdk.is_none(), valid, "the SDK and {height}: {sdk:?}");
        if valid {
            let tree = app.world.get_resource::<UiTree>().unwrap();
            let sizes: Vec<_> = texts(&app)
                .iter()
                .filter_map(|(id, _, _)| match &tree.get(*id)?.props {
                    ElementProps::Text(text) => Some(text.size),
                    _ => None,
                })
                .collect();
            assert_eq!(sizes, [TextSize::Height(height)]);
        } else {
            assert!(
                sdk.is_some_and(|error| error.contains("RangeError: Text.size")),
                "{height}"
            );
        }

        let mut tree = UiTree::new();
        let layer = Element {
            parent: None,
            owner: OwnerId(1),
            props: ElementProps::Layer(LayerProps::default()),
        };
        tree.insert(ElementId(1), layer).unwrap();
        let text = Element {
            parent: Some(ElementId(1)),
            owner: OwnerId(1),
            props: ElementProps::Text(TextProps {
                content: "Night 1".to_owned(),
                font: None,
                size: TextSize::Height(height),
                color: UiColor::hex(0xF2EEE6),
                outline: None,
                emissive: TextProps::DEFAULT_EMISSIVE,
            }),
        };
        assert_eq!(
            tree.insert(ElementId(2), text).is_ok(),
            valid,
            "the tree and {height}"
        );
    }
}

#[test]
fn a_wrong_theme_or_control_font_names_its_owner() {
    for (value, control) in [
        ("theme", "Theme"),
        ("button", "Button"),
        ("toggle", "Toggle"),
    ] {
        let app = start_with("WrongText", &json!({ "value": value }));
        let error = script_error(&app).expect("the font gives a script error");
        assert!(
            error.contains(&format!(
                "RangeError: {control}.font needs a .ttf or .otf path from [ui] fonts, such as \
                 fonts/Bangers-Regular.ttf. It got \"Bangers\"."
            )),
            "{value}: {error}"
        );
    }
}

#[test]
fn a_font_that_phi_toml_does_not_list_is_an_error_with_the_nearest_path() {
    for (value, element) in [("unlisted", "text 1"), ("choice", "choice 1")] {
        let app = start_with("WrongText", &json!({ "value": value }));
        let error = script_error(&app).expect("the font gives a script error");
        assert!(
            error.contains(&format!(
                "{element}: phi.toml has no font fonts/Exo2-Regulr.ttf. It has {EXO}. Did you \
                 mean {EXO}? Phi reads phi.toml at start, so restart the game after you add a \
                 font."
            )),
            "{value}: {error}"
        );
        let unlisted = Some(FontPath::new("fonts/Exo2-Regulr.ttf"));
        assert!(
            texts(&app).iter().all(|(_, _, font)| *font != unlisted),
            "{value}: the tree has no text in the font"
        );
    }
}
