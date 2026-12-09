use std::{collections::BTreeMap, path::Path};

use phi_core::{Name, Transform3D};
use phi_engine::{GameState, LoadedProject, ReplayInput};
use phi_script::{ScriptRuntime, ScriptSource};

#[test]
fn a_compound_body_falls_and_keeps_its_child_shapes() {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/physics_compound_replay");
    let mut app = LoadedProject::from_sources(
        include_str!("fixtures/physics_compound_replay/phi.toml"),
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            include_str!("fixtures/physics_compound_replay/scenes/main.scn").to_owned(),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(fixture.join("scripts/index.ts")),
    )
    .unwrap()
    .build_app(true)
    .unwrap();

    let mut states = Vec::new();
    for _ in 0..120 {
        ReplayInput::default().step_fixed(&mut app).unwrap();
        states.push(GameState::of(&app.world));
    }
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let final_positions = &states.last().unwrap().positions;
    assert!((final_positions["Compound"][1] - 0.5).abs() < 0.03);
    for (name, expected) in [("Left", [-1.0, 0.0, 0.0]), ("Right", [1.0, 0.0, 0.0])] {
        let child = app
            .world
            .query::<Name>()
            .into_iter()
            .find(|(_, candidate)| candidate.0 == name)
            .unwrap()
            .0;
        assert_eq!(
            app.world
                .get_component::<Transform3D>(child)
                .unwrap()
                .position
                .to_array(),
            expected
        );
        assert!((final_positions[name][1] - final_positions["Compound"][1]).abs() < 0.03);
    }

    let recording = fixture.join("recording.jsonl");
    if std::env::var_os("PHI_RECORD_REPLAY").is_some() {
        let json = states
            .iter()
            .map(serde_json::to_string)
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .join("\n");
        std::fs::write(&recording, format!("{json}\n")).unwrap();
    }
    let expected: Vec<GameState> = std::fs::read_to_string(recording)
        .unwrap()
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(states, expected);
}
