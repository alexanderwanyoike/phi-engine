//! The vibration strength of the player in the settings file.

use phi_storage::Storage;
use serde_json::json;

use super::game::{report, Game, DT};

#[test]
fn a_saved_strength_is_there_in_the_first_script_step_of_the_next_start() {
    let folder = tempfile::tempdir().unwrap();
    let mut first = Game::new(folder.path())
        .script("SaveVibration", &json!({ "strength": 0.6 }))
        .start();
    first.tick(DT);
    first.world.resource_or_default::<Storage>().finish();
    drop(first);

    let mut second = Game::new(folder.path())
        .script("ReadVibration", &json!({}))
        .start();
    second.tick(DT);

    assert_eq!(report(&second, "vibration"), json!({ "settings": 0.6 }));
}
