use std::{collections::BTreeMap, path::Path};

use phi_engine::{GameState, LoadedProject, ReplayInput};
use phi_script::{ScriptRuntime, ScriptSource};

#[test]
fn a_rotating_parent_and_its_platform_give_the_recorded_crate_positions() {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/physics_parent_replay");
    let mut app = LoadedProject::from_sources(
        include_str!("fixtures/physics_parent_replay/phi.toml"),
        BTreeMap::from([(
            "scenes/main.scn".to_owned(),
            include_str!("fixtures/physics_parent_replay/scenes/main.scn").to_owned(),
        )]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(fixture.join("scripts/index.ts")),
    )
    .unwrap()
    .build_app(true)
    .unwrap();

    let mut states = Vec::new();
    for _ in 0..90 {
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
    let last = &states.last().unwrap().positions["Crate"];
    assert!(
        last[2] < -0.3 && last[1] > 0.5,
        "the crate moved with the platform: {last:?}"
    );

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
