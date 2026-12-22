use serde_json::{json, Value};

use super::{check_rpc_flags, rpc_command};
use crate::flags::split_words;

/// The method and the parameters of the line `phi rpc <line>`.
fn request(line: &str) -> Option<(&'static str, Value)> {
    let line: Vec<&str> = line.split_whitespace().collect();
    let words = split_words(&line);
    check_rpc_flags(&words).ok()?;
    rpc_command(words[0].text(), &words[1..]).ok()
}

#[test]
fn a_window_command_changes_one_value_and_can_keep_it() {
    for (line, params) in [
        ("window-mode windowed", json!({ "window_mode": "windowed" })),
        (
            "window-mode fullscreen",
            json!({ "window_mode": "fullscreen" }),
        ),
        (
            "display-mode 2560x1440@144",
            json!({ "mode": { "width": 2560, "height": 1440, "refresh_rate": 144 } }),
        ),
        (
            "window-size 1280x720",
            json!({ "size": { "width": 1280, "height": 720 } }),
        ),
        ("monitor headless-2", json!({ "monitor": "headless-2" })),
    ] {
        assert_eq!(
            request(line),
            Some(("render.set_display", params.clone())),
            "{line}"
        );

        let mut kept = params;
        kept["keep"] = json!(true);
        let line = format!("{line} --keep");
        assert_eq!(request(&line), Some(("render.set_display", kept)), "{line}");
    }
    assert_eq!(
        request("window-mode --keep borderless"),
        Some((
            "render.set_display",
            json!({ "window_mode": "borderless", "keep": true })
        ))
    );
}

#[test]
fn the_commands_that_read_confirm_and_revert_take_no_arguments() {
    for (command, method) in [
        ("display", "render.display"),
        ("confirm-display", "render.confirm_display"),
        ("revert-display", "render.revert_display"),
    ] {
        assert_eq!(request(command), Some((method, json!({}))));
        assert_eq!(request(&format!("{command} --keep")), None);
        assert_eq!(request(&format!("{command} extra")), None);
    }
}

#[test]
fn a_display_command_with_a_wrong_value_is_not_a_request() {
    for line in [
        "window-mode",
        "window-mode maximized",
        "window-mode borderless --keep --keep",
        "window-mode borderless --keep=true",
        "display-mode 2560x1440",
        "display-mode 2560@144",
        "display-mode 2560x1440@fast",
        "window-size 1280",
        "window-size 1280x720@60",
        "window-size",
        "monitor",
        "monitor a b",
        // These two values never wait, so there is nothing to keep.
        "vsync on --keep",
        "frame-limit 60 --keep",
    ] {
        assert_eq!(request(line), None, "{line}");
    }
}
