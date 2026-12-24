#[cfg(feature = "live_tools")]
mod agent;
mod display;
mod game;
mod page;
mod reset;
mod script;
mod vibration;
mod volumes;

use std::fs;

use phi_render::{
    AmbientOcclusion, Confirm, DisplayControl, DisplayPatch, DisplaySettings, FrameLimit,
    GraphicsSettings, Msaa, RenderPreference, RenderSettings, ShadowQuality, WindowMode,
};
use phi_storage::SettingsActions;
use serde_json::json;

use game::{
    display, level, report, save, set_text_scale, settings_file, text_scale, try_save,
    write_settings_file, Game, DT,
};

#[test]
fn a_saved_text_scale_is_there_in_the_next_start_before_the_first_script_step() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    set_text_scale(&mut app, 1.5);
    save(&mut app);

    let mut app = Game::new(folder.path()).start();

    assert_eq!(text_scale(&app), 1.5);
    app.tick(DT);
    assert_eq!(report(&app, "text scale"), json!({ "settings": 1.5 }));
}

#[test]
fn a_save_writes_each_value_in_the_form_of_the_docs() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path())
        .tables(
            "[render]\nlevel = 'standard'\n[graphics]\nmsaa = 1\n\
             [audio.buses]\nmusic = { volume = 0.6 }\n",
        )
        .start();
    set_text_scale(&mut app, 1.1);
    let patch = DisplayPatch {
        vsync: Some(false),
        frame_limit: Some(FrameLimit::try_from(90).unwrap()),
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    let control = app.world.resource_or_default::<DisplayControl>();
    control.apply(&patch, Confirm::NotNeeded).unwrap();
    let changed_display = display(&app);
    let graphics = GraphicsSettings {
        msaa: Msaa::Off,
        fxaa: true,
        shadow_quality: ShadowQuality::Low,
        shadow_atlas_size: 2048.try_into().unwrap(),
        max_shadowed_point_lights: 3.try_into().unwrap(),
        max_shadowed_spot_lights: 2.try_into().unwrap(),
        ambient_occlusion: AmbientOcclusion::Medium,
    };
    app.world.insert_resource(graphics);

    save(&mut app);

    assert_eq!(
        settings_file(folder.path()),
        "version = 3\n\n\
         [display]\nvsync = false\nframe_limit = 90\nwindow_mode = \"borderless\"\n\n\
         [graphics]\nmsaa = 1\nfxaa = true\nshadow_quality = \"low\"\nshadow_atlas_size = 2048\n\
         max_shadowed_point_lights = 3\nmax_shadowed_spot_lights = 2\n\
         ambient_occlusion = \"medium\"\n\n\
         [render]\nlevel = \"standard\"\n\n\
         [audio]\nvolume = 1.0\n\n\
         [audio.buses.music]\nvolume = 0.6\nmuted = false\n\n\
         [input]\nvibration = 1.0\n\n\
         [ui]\ntext_scale = 1.1\n"
    );
    // The game has different defaults after an update, but the player keeps each choice.
    let app = Game::new(folder.path())
        .tables("[render]\nlevel = 'basic'\n")
        .start();
    assert_eq!(text_scale(&app), 1.1);
    assert_eq!(display(&app), changed_display);
    assert_eq!(
        app.world.get_resource::<GraphicsSettings>(),
        Some(&graphics)
    );
    assert_eq!(level(&app), RenderPreference::Standard);
}

#[test]
fn a_display_change_that_waits_is_not_saved() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    let patch = DisplayPatch {
        window_mode: Some(WindowMode::Borderless),
        ..DisplayPatch::default()
    };
    let control = app.world.resource_or_default::<DisplayControl>();
    control.apply(&patch, Confirm::default()).unwrap();
    assert_eq!(display(&app).window_mode, WindowMode::Borderless);

    save(&mut app);

    let app = Game::new(folder.path()).start();
    assert_eq!(display(&app).window_mode, WindowMode::Windowed);
}

#[test]
fn a_file_of_release_0_13_gets_the_version_at_the_next_save() {
    let folder = tempfile::tempdir().unwrap();
    let old =
        "[display]\nframe_limit = 90\n[render]\nlevel = 'standard'\n[graphics]\nfxaa = true\n";
    write_settings_file(folder.path(), old);

    let mut app = Game::new(folder.path())
        .tables("[display]\nvsync = false\n[graphics]\nmsaa = 1\n")
        .start();

    assert_eq!(
        display(&app),
        DisplaySettings {
            vsync: false,
            frame_limit: FrameLimit::try_from(90).unwrap(),
            ..DisplaySettings::default()
        }
    );
    assert_eq!(
        app.world.get_resource::<GraphicsSettings>(),
        Some(&GraphicsSettings {
            msaa: Msaa::Off,
            fxaa: true,
            ..GraphicsSettings::default()
        })
    );
    assert_eq!(level(&app), RenderPreference::Standard);
    assert_eq!(settings_file(folder.path()), old);
    save(&mut app);
    assert!(settings_file(folder.path()).starts_with("version = 3\n"));
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn a_file_that_the_game_cannot_use_changes_no_setting_and_the_first_save_keeps_it() {
    for (text, kept) in [
        ("[display\n", "settings.bad.toml"),
        ("[ui]\ntext_scale = 3\n", "settings.bad.toml"),
        ("[input]\nvibration = 2\n", "settings.bad.toml"),
        ("[display]\nvsnyc = false\n", "settings.bad.toml"),
        ("version = 'one'\n", "settings.bad.toml"),
        ("version = 4\n[new]\nvalue = 1\n", "settings.newer.toml"),
        ("version = 5000000000\n", "settings.newer.toml"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let text = format!("{text}\n[render]\nlevel = \"standard\"\n");
        write_settings_file(folder.path(), &text);

        let mut app = Game::new(folder.path())
            .tables("[render]\nlevel = 'basic'\n")
            .start();

        assert_eq!(level(&app), RenderPreference::Basic, "{text}");
        assert_eq!(settings_file(folder.path()), text);
        save(&mut app);
        assert_eq!(fs::read_to_string(folder.path().join(kept)).unwrap(), text);
        assert!(settings_file(folder.path()).contains("level = \"basic\""));
    }
}

#[test]
fn a_file_that_phi_cannot_read_stays_and_the_save_gives_an_error() {
    let folder = tempfile::tempdir().unwrap();
    // Phi cannot read a folder as a file, on each system and for each user.
    fs::create_dir(folder.path().join("settings.toml")).unwrap();
    let mut app = Game::new(folder.path()).start();

    let error = try_save(&mut app)
        .expect_err("the save must fail")
        .to_string();

    assert!(error.contains("cannot read settings.toml"), "{error}");
    assert!(folder.path().join("settings.toml").is_dir());
}

#[test]
fn the_level_of_the_command_line_is_not_saved() {
    let folder = tempfile::tempdir().unwrap();
    let start = || {
        Game::new(folder.path())
            .tables("[render]\nlevel = 'full'\n")
            .level(RenderPreference::Basic)
            .start()
    };
    // With no file, the level of the player is the level of `phi.toml`.
    let mut app = start();
    assert_eq!(level(&app), RenderPreference::Basic);
    save(&mut app);
    assert!(settings_file(folder.path()).contains("level = \"full\""));

    write_settings_file(folder.path(), "[render]\nlevel = 'standard'\n");
    let mut app = start();
    assert_eq!(level(&app), RenderPreference::Basic);
    save(&mut app);
    assert!(settings_file(folder.path()).contains("level = \"standard\""));

    // An agent can select a different level while the game runs.
    let mut app = start();
    app.world.resource_or_default::<RenderSettings>().level = RenderPreference::Auto;
    save(&mut app);
    assert!(settings_file(folder.path()).contains("level = \"auto\""));
}

#[test]
fn the_actions_give_all_values_of_the_settings() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = Game::new(folder.path()).start();
    set_text_scale(&mut app, 1.1);
    let actions = app.world.get_resource::<SettingsActions>().unwrap();

    let values = (actions.read)(&app.world);

    assert_eq!(values["ui"], json!({ "text_scale": 1.1 }));
    assert_eq!(values["render"], json!({ "level": "auto" }));
    assert_eq!(values["display"]["window_mode"], "windowed");
    assert_eq!(values["graphics"]["msaa"], 4);
    assert_eq!(values["audio"], json!({ "volume": 1.0, "buses": {} }));
}

#[test]
fn a_text_that_the_game_cannot_use_gives_the_field_and_the_line() {
    for (text, field, line) in [
        ("[display]\nvsnyc = false\n", "vsnyc", "line 2"),
        ("[display]\nframe_limit = 5\n", "frame_limit", "line 2"),
        ("\n[ui]\ntext_scale = 3\n", "text_scale", "line 3"),
        ("[render]\nlevel = 'high'\n", "level", "line 2"),
        ("[graphics]\nmsaa = 3\n", "msaa", "line 2"),
        ("[audio]\nvolume = -1\n", "volume", "line 2"),
        ("[input]\nvibration = 2\n", "vibration", "line 2"),
        ("[audio.buses]\n'1' = {}\n", "such as music", "line 2"),
        ("[audio.buses.music]\nlevel = 1\n", "level", "line 2"),
    ] {
        let Err(phi_storage::SettingsFault::Damaged { reason }) =
            super::PlayerSettings::parse(text.as_bytes())
        else {
            panic!("{text} is not damaged");
        };
        assert!(reason.contains(field), "{reason}");
        assert!(reason.contains(line), "{reason}");
    }
}

#[test]
fn a_file_that_is_not_utf_8_gives_a_clear_reason() {
    // The start of a UTF-16 file of a Windows editor.
    let text = b"\xff\xfe[\0u\0i\0]\0";

    let fault = super::PlayerSettings::parse(text).unwrap_err();

    let reason = "the file is not UTF-8 text".to_owned();
    assert_eq!(fault, phi_storage::SettingsFault::Damaged { reason });
}
