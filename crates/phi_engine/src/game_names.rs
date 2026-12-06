#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::project::parse_manifest;

    fn sources(manifest_text: &str, scenes: &[&str]) -> ProjectSources {
        ProjectSources {
            manifest_text: manifest_text.to_owned(),
            manifest: parse_manifest(manifest_text).expect("a valid phi.toml"),
            scenes: scenes
                .iter()
                .map(|&path| (path.to_owned(), String::new()))
                .collect(),
            fonts: BTreeMap::new(),
        }
    }

    fn names(manifest_text: &str, scenes: &[&str]) -> String {
        GameNames::from_sources(&sources(manifest_text, scenes)).to_typescript()
    }

    const GAME: &str = r#"
[project]
name = "Game"
entry_scene = "scenes/main.json"

[input.actions]
jump = [{ device = "key", code = "Space" }]
dash = [{ device = "key", code = "Shift" }]

[input.axes.move_x]
positive = [{ device = "key", code = "D" }]
negative = [{ device = "key", code = "A" }]
"#;

    #[test]
    fn the_file_lists_each_kind_of_name_in_sorted_order() {
        let text = names(GAME, &["scenes/title.json", "scenes/main.json"]);
        assert_eq!(
            text,
            r#"// Made by phi from phi.toml and the scene files. Do not change it by hand.
// Run `phi types` to write it again.
export {};

declare module "phi-engine/game" {
  interface GameNames {
    actions:
      | "dash"
      | "jump"
      | "pause"
      | "ui_accept"
      | "ui_back"
      | "ui_down"
      | "ui_left"
      | "ui_right"
      | "ui_up";
    axes:
      | "move_x";
    scenes:
      | "scenes/main.json"
      | "scenes/title.json";
  }
}
"#
        );
    }

    #[test]
    fn the_ui_actions_are_names_also_when_phi_toml_has_no_actions() {
        let text = names("[project]\nname = 'Game'\n", &[]);
        for action in phi_ui::UiAction::names() {
            assert!(text.contains(&format!("| \"{action}\"")), "{action}: {text}");
        }
    }

    #[test]
    fn a_kind_with_no_names_is_never() {
        let text = names("[project]\nname = 'Game'\n", &[]);
        assert!(text.contains("    axes: never;\n"), "{text}");
        assert!(text.contains("    scenes: never;\n"), "{text}");
    }

    #[test]
    fn a_name_is_a_json_string() {
        let manifest = "[project]\nname = 'Game'\n[input.actions]\n'say \"hi\" \\ now' = []\n";
        let text = names(manifest, &[]);
        assert!(
            text.contains(r#"      | "say \"hi\" \\ now""#),
            "the name is not escaped: {text}"
        );
    }

    #[test]
    fn the_same_project_always_gives_the_same_text() {
        // phi.toml keeps the actions in a HashMap, so each parse can give another order.
        let first = names(GAME, &["scenes/main.json"]);
        for _ in 0..8 {
            assert_eq!(names(GAME, &["scenes/main.json"]), first);
        }
    }
}
