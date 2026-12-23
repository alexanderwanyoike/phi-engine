use std::fs;

use phi_test_log::log_text;

use crate::save_folder::SaveFolder;
use crate::slot_id::SlotId;

#[test]
fn only_the_read_at_the_start_gives_a_warning_for_a_damaged_save() {
    let game = tempfile::tempdir().unwrap();
    let folder = SaveFolder::new(game.path());
    let id = SlotId {
        file: "progress".parse().unwrap(),
        slot: "main".parse().unwrap(),
    };
    let file = folder.main_file(&id);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "{ half").unwrap();

    let log = log_text(|| {
        folder.read_slots();
        folder.read_slot(&id);
    });

    let warnings = log
        .lines()
        .filter(|line| line.contains("The save is damaged"));
    assert_eq!(warnings.count(), 1, "{log}");
}
