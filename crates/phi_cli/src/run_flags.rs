use crate::unknown_command::unknown_flag_line;

/// The flags of `phi run` that a value follows.
const VALUE_FLAGS: &[&str] = &["--screenshot", "--frames", "--size", "--render-level"];

/// The flags of `phi run` that no value follows.
const SWITCHES: &[&str] = &["--mcp", "--rpc"];

/// Refuses a flag that `phi run` does not know, because the run options find each flag by its
/// name and so would ignore a misspelt one. The value of a flag can start with `-`, such as a
/// negative number, so the word after a value flag is not checked.
pub fn check_run_flags(args: &[String]) -> Result<(), String> {
    let mut rest = args.iter().map(String::as_str);
    while let Some(arg) = rest.next() {
        if VALUE_FLAGS.contains(&arg) {
            rest.next();
        } else if arg.starts_with('-') && !SWITCHES.contains(&arg) {
            let known: Vec<&str> = VALUE_FLAGS.iter().chain(SWITCHES).copied().collect();
            return Err(unknown_flag_line(arg, &known));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(args: &[&str]) -> Result<(), String> {
        check_run_flags(&args.iter().map(|&arg| arg.to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn the_known_flags_and_their_values_pass() {
        assert_eq!(
            check(&[
                "--screenshot",
                "-shot.png",
                "--frames",
                "2",
                "--size",
                "640x400",
                "--render-level",
                "basic",
                "--mcp",
                "--rpc",
            ]),
            Ok(())
        );
    }

    #[test]
    fn a_short_flag_that_phi_run_does_not_know_is_refused() {
        assert_eq!(
            check(&["-s"]),
            Err("unknown flag \"-s\". Run phi --help to see the commands.".to_owned())
        );
    }
}
