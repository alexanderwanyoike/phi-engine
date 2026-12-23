//! The rules of the settings in a page, with a storage that is only in memory.
//! `tests/web/scriptSettings.spec.ts` checks them in Chrome.

use std::collections::BTreeMap;

use crate::browser_saves::BrowserSaves;
use crate::browser_settings::BrowserSettings;
use crate::fake_page::FakePage;
use crate::save_data::SaveData;
use crate::settings_fault::SettingsFault;
use crate::settings_state::SettingsState;
use crate::storage::Storage;

const KEY: &str = "phi/Game A/settings";

/// A form of settings for these tests, because the store does not know the form of the engine.
fn parse(text: &[u8]) -> Result<String, SettingsFault> {
    match text {
        b"newer" => Err(SettingsFault::Newer),
        b"damaged" => Err(SettingsFault::Damaged {
            reason: "line 1".to_owned(),
        }),
        _ => Ok(String::from_utf8(text.to_vec()).unwrap()),
    }
}

fn open(page: &FakePage) -> Storage {
    open_game(page, "Game A")
}

fn open_game(page: &FakePage, game: &str) -> Storage {
    Storage::with_saves(BrowserSaves::open(Box::new(page.clone()), game))
}

/// Saves the settings and gives the state. A write in a page ends at once.
fn save(storage: &mut Storage, text: &str) -> SettingsState {
    let _ = storage.write_settings(text.to_owned(), |text| parse(text).map(drop));
    storage.settings_state()
}

fn load(page: &FakePage) -> Option<String> {
    open(page).load_settings(parse)
}

fn values<const N: usize>(values: [(&str, &str); N]) -> BTreeMap<String, String> {
    values
        .map(|(key, text)| (key.to_owned(), text.to_owned()))
        .into()
}

fn failed(reason: &str) -> SettingsState {
    SettingsState::Failed {
        reason: reason.to_owned(),
    }
}

#[test]
fn saved_settings_are_there_at_the_next_start() {
    let page = FakePage::new();
    let mut storage = open(&page);
    assert_eq!(storage.load_settings(parse), None);

    assert_eq!(save(&mut storage, "one"), SettingsState::Saved);
    assert_eq!(save(&mut storage, "two"), SettingsState::Saved);

    assert_eq!(load(&page).as_deref(), Some("two"));
    assert_eq!(page.values(), values([(KEY, "two")]));
    // The settings are not a slot.
    assert_eq!(open(&page).slots().count(), 0);
}

#[test]
fn two_games_on_one_origin_have_different_settings() {
    let page = FakePage::new();
    save(&mut open_game(&page, "Game A"), "one");
    save(&mut open_game(&page, "Game/B"), "two");

    let expected = values([(KEY, "one"), ("phi/Game_B/settings", "two")]);
    assert_eq!(page.values(), expected);
}

#[test]
fn the_first_save_keeps_settings_that_the_game_cannot_use() {
    for (old, first, second) in [
        (
            "damaged",
            "phi/Game A/settings.bad",
            "phi/Game A/settings.bad-2",
        ),
        (
            "newer",
            "phi/Game A/settings.newer",
            "phi/Game A/settings.newer-2",
        ),
    ] {
        let page = FakePage::new();
        page.put(KEY, old);
        let mut storage = open(&page);
        assert_eq!(storage.load_settings(parse), None);
        assert_eq!(page.values(), values([(KEY, old)]));

        assert_eq!(save(&mut storage, "one"), SettingsState::Saved);
        assert_eq!(save(&mut storage, "two"), SettingsState::Saved);
        assert_eq!(page.values(), values([(KEY, "two"), (first, old)]));

        // A different tab can also write such a value while this game runs.
        page.put(KEY, old);
        assert_eq!(save(&mut storage, "three"), SettingsState::Saved);
        let expected = values([(KEY, "three"), (first, old), (second, old)]);
        assert_eq!(page.values(), expected);
    }
}

/// The game did not use the damaged value, so it does not know the values of the other tab.
#[test]
fn the_first_save_keeps_a_value_that_a_different_tab_corrected() {
    let page = FakePage::new();
    page.put(KEY, "damaged");
    let mut storage = open(&page);
    page.put(KEY, "corrected");

    assert_eq!(save(&mut storage, "one"), SettingsState::Saved);
    assert_eq!(save(&mut storage, "two"), SettingsState::Saved);

    let expected = values([(KEY, "two"), ("phi/Game A/settings.bad", "corrected")]);
    assert_eq!(page.values(), expected);
}

#[test]
fn the_last_save_of_two_tabs_stays() {
    let page = FakePage::new();
    let mut first = open(&page);
    let mut second = open(&page);

    assert_eq!(save(&mut first, "one"), SettingsState::Saved);
    assert_eq!(save(&mut second, "two"), SettingsState::Saved);
    assert_eq!(save(&mut first, "three"), SettingsState::Saved);

    assert_eq!(page.values(), values([(KEY, "three")]));
}

#[test]
fn a_full_storage_keeps_the_old_settings() {
    let page = FakePage::new();
    let mut storage = open(&page);
    save(&mut storage, "one");
    page.set_free_bytes(2);

    let no_space = "cannot save the settings: Phi cannot write phi/Game A/settings (no storage \
                    space)";
    assert_eq!(save(&mut storage, "a long text"), failed(no_space));

    assert_eq!(page.values(), values([(KEY, "one")]));
}

#[test]
fn damaged_settings_with_no_space_for_their_copy_stay_in_their_key() {
    let page = FakePage::new();
    page.put(KEY, "damaged");
    let mut storage = open(&page);
    page.set_free_bytes(2);

    let no_space = "cannot save the settings: Phi cannot copy the old phi/Game A/settings (no \
                    storage space)";
    assert_eq!(save(&mut storage, "one"), failed(no_space));
    assert_eq!(page.values(), values([(KEY, "damaged")]));

    page.set_free_bytes(100);
    assert_eq!(save(&mut storage, "one"), SettingsState::Saved);
    let expected = values([(KEY, "one"), ("phi/Game A/settings.bad", "damaged")]);
    assert_eq!(page.values(), expected);
}

const BLOCKED: &str = "cannot save the settings: the browser blocks the storage of this page \
                       (permission denied). Permit site data for this page in the browser, then \
                       load the page again";

#[test]
fn a_blocked_storage_gives_the_reason() {
    let page = FakePage::new();
    page.block();
    let mut storage = open(&page);
    assert_eq!(storage.load_settings(parse), None);

    assert_eq!(save(&mut storage, "one"), failed(BLOCKED));

    assert!(page.values().is_empty());
}

#[test]
fn a_storage_that_the_browser_blocks_later_keeps_the_old_settings() {
    let page = FakePage::new();
    let mut storage = open(&page);
    save(&mut storage, "one");
    page.block();

    assert_eq!(save(&mut storage, "two"), failed(BLOCKED));

    assert_eq!(page.values(), values([(KEY, "one")]));
}

#[test]
fn settings_that_are_too_large_stay() {
    let page = FakePage::new();
    let large = " ".repeat(SaveData::MAX_FILE_BYTES + 1);
    page.put(KEY, &large);
    let mut storage = open(&page);
    assert_eq!(storage.load_settings(parse), None);

    let too_large = "cannot save the settings: the value with the old settings is too large for \
                     this version of the game. Start a newer version of the game";
    assert_eq!(save(&mut storage, "one"), failed(too_large));

    assert_eq!(page.values()[KEY], large);
}

#[test]
fn settings_that_the_page_cannot_read_give_a_warning() {
    let page = FakePage::new();
    page.block();

    let log = phi_test_log::log_text(|| {
        BrowserSettings::new("Game A").load(&page);
    });

    let lines: Vec<_> = log
        .lines()
        .filter(|line| line.contains("Cannot read"))
        .collect();
    assert_eq!(lines.len(), 1, "{log}");
    assert!(lines[0].contains("WARN"), "{log}");
}
