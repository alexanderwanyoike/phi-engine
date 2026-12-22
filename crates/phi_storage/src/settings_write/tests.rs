use std::fs;

use phi_test_log::log_text;

use super::write_settings;
use crate::settings_fault::SettingsFault;
use crate::settings_folder::SettingsFolder;
use crate::settings_job::SettingsJob;
use crate::write_state::WriteState;

#[test]
fn the_log_has_the_path_of_the_copy_one_time() {
    let game_folder = tempfile::tempdir().unwrap();
    let folder = SettingsFolder::new(game_folder.path().to_owned());
    fs::write(folder.file(), "damaged").unwrap();
    let job = SettingsJob {
        text: "one".to_owned(),
        check: |text| match text {
            b"damaged" => Err(SettingsFault::Damaged {
                reason: "line 1".to_owned(),
            }),
            _ => Ok(()),
        },
        start_fault: None,
    };

    let log = log_text(|| {
        for _ in 0..2 {
            assert_eq!(write_settings(&folder, &job), WriteState::Saved);
        }
    });

    let copy = game_folder.path().join("settings.bad.toml");
    let lines: Vec<_> = log.lines().filter(|line| line.contains("WARN")).collect();
    assert_eq!(lines.len(), 1, "{log}");
    assert!(lines[0].contains(&copy.display().to_string()), "{log}");
}
