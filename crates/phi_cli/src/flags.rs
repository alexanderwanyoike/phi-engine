use crate::unknown_command::unknown_flag_line;

/// The flags of one `phi` command. The parser of each command finds its flags by name, so this
/// list refuses a misspelt flag before the parser can ignore it or report it without a hint.
pub struct Flags {
    /// The flags that a value follows. The value can start with `-`, such as a negative number,
    /// so the word after such a flag is not checked.
    pub values: &'static [&'static str],
    /// The flags that no value follows.
    pub switches: &'static [&'static str],
}

impl Flags {
    /// A command with no flags.
    pub const NONE: Self = Self {
        values: &[],
        switches: &[],
    };

    /// Gives the one line for the first flag that is not in this list, with the nearest flag.
    pub fn check<'a>(&self, args: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
        let mut rest = args.into_iter();
        while let Some(arg) = rest.next() {
            if self.values.contains(&arg) {
                rest.next();
            } else if is_flag(arg) && !self.knows(arg) {
                let known: Vec<&str> = self.values.iter().chain(self.switches).copied().collect();
                return Err(unknown_flag_line(arg, &known));
            }
        }
        Ok(())
    }

    /// A switch, or a value flag with its value after `=`, such as `--render-texture=minimap`.
    fn knows(&self, arg: &str) -> bool {
        self.switches.contains(&arg)
            || arg
                .split_once('=')
                .is_some_and(|(name, _)| self.values.contains(&name))
    }
}

/// `--name` or `-n`. A negative number such as `-0.5` is a value, not a flag.
fn is_flag(arg: &str) -> bool {
    arg.starts_with("--")
        || arg
            .strip_prefix('-')
            .and_then(|rest| rest.chars().next())
            .is_some_and(|first| first.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: Flags = Flags {
        values: &["--screenshot", "--frames"],
        switches: &["--rpc"],
    };

    #[test]
    fn the_known_flags_their_values_and_negative_numbers_pass() {
        assert_eq!(
            RUN.check([
                "game",
                "--screenshot",
                "-shot.png",
                "--frames",
                "2",
                "--rpc",
                "-0.5",
                "--frames=3"
            ]),
            Ok(())
        );
    }

    #[test]
    fn an_unknown_long_or_short_flag_is_refused() {
        assert_eq!(
            RUN.check(["--screenshoot"]),
            Err("unknown flag \"--screenshoot\". Did you mean \"--screenshot\"?".to_owned())
        );
        assert_eq!(
            RUN.check(["-s"]),
            Err("unknown flag \"-s\". Run phi --help to see the commands.".to_owned())
        );
    }
}
