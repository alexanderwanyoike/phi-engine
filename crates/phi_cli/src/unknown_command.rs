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
    unknown_name_line("command", command, COMMANDS)
}

/// The one line for a name of the kind `kind` that is not in `known`, with the nearest name as a
/// hint.
pub fn unknown_name_line(kind: &str, name: &str, known: &[&str]) -> String {
    match nearest_name(name, known) {
        Some(nearest) => format!("unknown {kind} \"{name}\". Did you mean \"{nearest}\"?"),
        None => format!("unknown {kind} \"{name}\". Run phi --help to see the commands."),
    }
}

/// The one line for a flag that is not in `known`, the flags of its command, with the nearest
/// flag as a hint.
pub fn unknown_flag_line(flag: &str, known: &[&str]) -> String {
    unknown_name_line("flag", flag, known)
}
