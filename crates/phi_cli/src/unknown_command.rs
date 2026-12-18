use phi_engine::scene::nearest_name;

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
    "-h",
];

/// The one line for a command that phi does not know, with the nearest command as a hint.
pub fn unknown_command_line(command: &str) -> String {
    match nearest_name(command, COMMANDS) {
        Some(known) => format!("unknown command \"{command}\". Did you mean \"{known}\"?"),
        None => format!("unknown command \"{command}\". Run phi --help to see the commands."),
    }
}
