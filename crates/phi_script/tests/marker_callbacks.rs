//! The runtime keeps the `onMarker` callbacks by animator, name and owner.

use std::path::Path;
use std::process::Command;

#[test]
fn marker_callbacks_follow_the_owner_rules() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/marker_callbacks/marker_callbacks.ts");
    let output = Command::new("bun").arg(script).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let log: Vec<String> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        log,
        [
            "first again, frozen true, assets/models/fighter.glb",
            "second",
            "next step",
            "first again, frozen true, assets/models/fighter.glb",
            "second",
            "third",
            "second dies",
            "first again, frozen true, assets/models/fighter.glb",
            "third",
            "third leaves",
            "first again, frozen true, assets/models/fighter.glb",
            "second",
            "the animator dies in a callback",
            "first again, frozen true, assets/models/fighter.glb",
            "second kills",
            "the animator leaves",
        ]
    );
}
