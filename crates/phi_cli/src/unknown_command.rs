/// The commands and options that a hint can name. `build-web-engine` is not in the help, so a hint
/// does not name it.
const COMMANDS: &[&str] = &[
    "run",
    "new",
    "rpc",
    "build",
    "types",
    "asset",
    "--version",
    "-V",
    "--help",
];

/// The one line for a command that phi does not know, with the nearest command as a hint.
pub fn unknown_command_line(command: &str) -> String {
    // An edit distance of 3 or more is a different word, as in nearest_name of phi_scene.
    let nearest = COMMANDS
        .iter()
        .map(|known| (strsim::levenshtein(command, known), *known))
        .filter(|(distance, _)| *distance < 3)
        .min_by_key(|(distance, _)| *distance);
    match nearest {
        Some((_, known)) => format!("unknown command \"{command}\". Did you mean \"{known}\"?"),
        None => format!("unknown command \"{command}\". Run phi --help to see the commands."),
    }
}
