use std::iter::{Copied, Peekable};
use std::slice;

use crate::unknown_command::unknown_flag_line;

/// One word of a `phi` command line. Each command checks its flags and reads its arguments from
/// these words, so all commands read a flag and its value in the same way. This is the model of
/// the lexopt crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word<'a> {
    /// `--name` or `-n`, with no `=value`.
    Flag(&'a str),
    Value(&'a str),
    /// The value after `=` of a flag. Only a value flag can take it.
    Attached(&'a str),
}

impl<'a> Word<'a> {
    /// The name of a flag or the text of a value.
    pub fn text(self) -> &'a str {
        match self {
            Self::Flag(text) | Self::Value(text) | Self::Attached(text) => text,
        }
    }
}

/// Splits the arguments of a command into words. `--name=value` gives the flag `--name` and the
/// attached value `value`, so a value after `=` stays a value also when it starts with `-`. Each other
/// argument that starts with `-` and is not a number, such as `-0.5`, is a flag.
pub fn split_words<S: AsRef<str>>(args: &[S]) -> Vec<Word<'_>> {
    let mut words = Vec::with_capacity(args.len());
    for arg in args.iter().map(AsRef::as_ref) {
        match arg.split_once('=') {
            Some((name, value)) if arg.starts_with("--") => {
                words.push(Word::Flag(name));
                words.push(Word::Attached(value));
            }
            _ if is_flag(arg) => words.push(Word::Flag(arg)),
            _ => words.push(Word::Value(arg)),
        }
    }
    words
}

fn is_flag(arg: &str) -> bool {
    arg.starts_with("--")
        || arg
            .strip_prefix('-')
            .and_then(|rest| rest.chars().next())
            .is_some_and(|first| first.is_ascii_alphabetic())
}

/// The words of a command in order. A value flag reads its value with [`Words::value`].
pub struct Words<'w, 'a>(Peekable<Copied<slice::Iter<'w, Word<'a>>>>);

impl<'w, 'a> Words<'w, 'a> {
    pub fn new(words: &'w [Word<'a>]) -> Self {
        Self(words.iter().copied().peekable())
    }

    /// Takes the next word if it is a value. A value flag that a flag follows has no value.
    pub fn value(&mut self) -> Option<&'a str> {
        self.0
            .next_if(|word| matches!(word, Word::Value(_) | Word::Attached(_)))
            .map(Word::text)
    }

    /// Takes the next word if it is the value after `=` of the flag before it.
    fn attached(&mut self) -> Option<&'a str> {
        self.0
            .next_if(|word| matches!(word, Word::Attached(_)))
            .map(Word::text)
    }
}

impl<'a> Iterator for Words<'_, 'a> {
    type Item = Word<'a>;

    fn next(&mut self) -> Option<Word<'a>> {
        self.0.next()
    }
}

/// The value after the first `flag` in `words`: `None` with no `flag`, and `Some(None)` when no
/// value follows it.
pub fn value_of<'a>(words: &[Word<'a>], flag: &str) -> Option<Option<&'a str>> {
    let index = words.iter().position(|&word| word == Word::Flag(flag))?;
    let mut rest = Words::new(&words[index + 1..]);
    Some(rest.value())
}

/// The flags of one `phi` command. The parser of each command finds its flags by name, so this
/// list refuses a misspelt flag before the parser can ignore it or report it without a hint.
pub struct Flags {
    /// The flags that a value follows.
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

    /// Gives the one line for the first flag of `command` that is not in this list, with the
    /// nearest flag.
    pub fn check(&self, command: &str, words: &[Word]) -> Result<(), String> {
        let mut rest = Words::new(words);
        while let Some(word) = rest.next() {
            let Word::Flag(flag) = word else {
                continue;
            };
            // phi gives no arguments to another program, so `--` can only be a mistake.
            if flag == "--" {
                return Err("phi takes no \"--\" separator.".to_owned());
            }
            if self.values.contains(&flag) {
                if rest.value() == Some("") {
                    return Err(format!("flag \"{flag}\" needs a value."));
                }
            } else if self.switches.contains(&flag) {
                if rest.attached().is_some() {
                    return Err(format!("flag \"{flag}\" takes no value."));
                }
            } else {
                let known: Vec<&str> = self.values.iter().chain(self.switches).copied().collect();
                return Err(unknown_flag_line(command, flag, &known));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: Flags = Flags {
        values: &["--screenshot", "--frames"],
        switches: &["--rpc"],
    };

    #[test]
    fn an_argument_is_a_flag_or_a_value() {
        assert_eq!(
            split_words(&[
                "game",
                "--rpc",
                "-h",
                "-0.5",
                "-",
                "--name=--value",
                "--empty="
            ]),
            [
                Word::Value("game"),
                Word::Flag("--rpc"),
                Word::Flag("-h"),
                Word::Value("-0.5"),
                Word::Value("-"),
                Word::Flag("--name"),
                Word::Attached("--value"),
                Word::Flag("--empty"),
                Word::Attached(""),
            ]
        );
    }

    #[test]
    fn the_known_flags_their_values_and_negative_numbers_pass() {
        let words = split_words(&[
            "game",
            "--screenshot=-shot.png",
            "--frames",
            "-2",
            "--rpc",
            "-0.5",
        ]);
        assert_eq!(RUN.check("run", &words), Ok(()));
    }

    #[test]
    fn a_value_flag_does_not_take_a_flag_as_its_value() {
        assert_eq!(
            RUN.check("run", &split_words(&["--screenshot", "--frams", "3"])),
            Err("unknown flag \"--frams\". Did you mean \"--frames\"?".to_owned())
        );
        let words = split_words(&["--screenshot", "--frames", "3"]);
        assert_eq!(value_of(&words, "--screenshot"), Some(None));
        assert_eq!(value_of(&words, "--frames"), Some(Some("3")));
        assert_eq!(value_of(&words, "--size"), None);
    }

    #[test]
    fn a_switch_refuses_a_value_after_an_equals_sign() {
        assert_eq!(
            RUN.check("run", &split_words(&["--rpc=false"])),
            Err("flag \"--rpc\" takes no value.".to_owned())
        );
        assert_eq!(RUN.check("run", &split_words(&["--rpc", "game"])), Ok(()));
    }

    #[test]
    fn a_value_flag_refuses_an_empty_value() {
        for args in [&["--frames="][..], &["--frames", ""]] {
            assert_eq!(
                RUN.check("run", &split_words(args)),
                Err("flag \"--frames\" needs a value.".to_owned())
            );
        }
    }

    #[test]
    fn an_unknown_long_or_short_flag_is_refused() {
        assert_eq!(
            RUN.check("run", &split_words(&["--screenshoot"])),
            Err("unknown flag \"--screenshoot\". Did you mean \"--screenshot\"?".to_owned())
        );
        assert_eq!(
            RUN.check("run", &split_words(&["-s"])),
            Err("unknown flag \"-s\". Run phi --help to see the flags of phi run.".to_owned())
        );
        assert_eq!(
            Flags::NONE.check("rpc state", &split_words(&["-s"])),
            Err("unknown flag \"-s\". phi rpc state takes no flags.".to_owned())
        );
    }
}
