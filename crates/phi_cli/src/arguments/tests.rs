use super::*;

const FRAMES: Flag = Flag::value("--frames");
const SCREENSHOT: Flag = Flag::value("--screenshot");
const RPC: Flag = Flag::switch("--rpc");

fn read(args: &[&str]) -> Result<Arguments, FlagError> {
    Arguments::read("run", &[SCREENSHOT, FRAMES, RPC], &mut parser_of(args))
}

fn error(args: &[&str]) -> String {
    read(args).unwrap_err().to_string()
}

#[test]
fn an_argument_is_a_flag_or_a_value() {
    let args = read(&["game", "--rpc", "-0.5", "-", "-1,2,3"]).unwrap();
    assert_eq!(args.values, ["game", "-0.5", "-", "-1,2,3"]);
    assert!(args.has(RPC));
    assert!(!args.has(FRAMES));
}

#[test]
fn a_value_comes_after_a_space_or_an_equals_sign() {
    for args in [["--frames", "-2"].as_slice(), &["--frames=-2"]] {
        let args = read(args).unwrap();
        assert_eq!(args.text_of(FRAMES), Ok(Some("-2")));
        assert!(args.values.is_empty());
    }
    let args = read(&["--screenshot=--shot=1.png", "game"]).unwrap();
    assert_eq!(args.value_of(SCREENSHOT), Some(OsStr::new("--shot=1.png")));
    assert_eq!(args.value_of(FRAMES), None);
    assert_eq!(args.values, ["game"]);
}

#[test]
fn a_value_flag_does_not_take_a_flag_as_its_value() {
    assert_eq!(
        error(&["--screenshot", "--frames", "3"]),
        "flag \"--screenshot\" needs a value."
    );
    assert_eq!(
        error(&["--screenshot", "--frams", "3"]),
        "unknown flag \"--frams\". Did you mean \"--frames\"?"
    );
}

#[test]
fn a_value_flag_refuses_an_empty_value() {
    for args in [["--frames="].as_slice(), &["--frames", ""], &["--frames"]] {
        assert_eq!(error(args), "flag \"--frames\" needs a value.");
    }
}

#[test]
fn a_switch_refuses_a_value_after_an_equals_sign() {
    assert_eq!(error(&["--rpc=false"]), "flag \"--rpc\" takes no value.");
    assert_eq!(read(&["--rpc", "game"]).unwrap().values, ["game"]);
}

#[test]
fn a_flag_comes_only_one_time() {
    assert_eq!(error(&["--rpc", "--rpc"]), "give --rpc only one time");
    assert_eq!(
        error(&["--frames", "2", "--frames=3"]),
        "give --frames only one time"
    );
}

#[test]
fn an_unknown_long_or_short_flag_is_refused() {
    assert_eq!(
        error(&["--screenshoot"]),
        "unknown flag \"--screenshoot\". Did you mean \"--screenshot\"?"
    );
    assert_eq!(
        error(&["--screenshoot=x.png"]),
        "unknown flag \"--screenshoot\". Did you mean \"--screenshot\"?"
    );
    assert_eq!(
        error(&["-frames", "3"]),
        "unknown flag \"-frames\". Did you mean \"--frames\"?"
    );
    assert_eq!(
        error(&["-s"]),
        "unknown flag \"-s\". Run phi --help to see the flags of phi run."
    );
}

#[test]
fn a_hint_names_only_the_flags_of_the_command() {
    let known = KnownFlags {
        command: "rpc state",
        own: &[],
        shared: &[Flag::value("--project")],
    };
    let mut parser = parser_of(&["--project", "game"]);
    assert!(Arguments::read_known(known, &mut parser).is_ok());
    let mut parser = parser_of(&["--projct", "game"]);
    assert_eq!(
        Arguments::read_known(known, &mut parser)
            .unwrap_err()
            .to_string(),
        "unknown flag \"--projct\". phi rpc state takes no flags."
    );
}

#[test]
fn the_separator_is_refused() {
    let line = "phi takes no \"--\" separator.";
    assert_eq!(error(&["game", "--", "--rpc"]), line);
    assert_eq!(error(&["--frames", "--", "3"]), line);
}

#[cfg(unix)]
#[test]
fn only_a_path_can_have_bytes_that_are_not_text() {
    use std::os::unix::ffi::OsStringExt;

    let folder = OsString::from_vec(b"game\xff".to_vec());
    let line = [folder.clone(), "--frames".into(), folder.clone()];
    let args = Arguments::read("run", &[FRAMES], &mut Parser::from_args(line)).unwrap();
    assert_eq!(args.values, [folder]);
    assert_eq!(
        args.text_of(FRAMES).unwrap_err().to_string(),
        "the argument \"game\u{fffd}\" is not UTF-8 text"
    );
}
