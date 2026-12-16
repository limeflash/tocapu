use std::process::Command;

fn tocapu(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_tocapu"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn version_prints_the_build_and_succeeds() {
    for flag in ["--version", "-V"] {
        let out = tocapu(&[flag]);
        assert!(out.status.success(), "{flag}");
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("tocapu {}\n", env!("CARGO_PKG_VERSION"))
        );
    }
}

#[test]
fn help_goes_to_stdout_and_a_wrong_line_to_stderr() {
    let out = tocapu(&["--help"]);
    assert!(out.status.success());
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .starts_with("Usage: tocapu install")
    );
    let out = tocapu(&["--no-such-command"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("tocapu --version")
    );
}
