use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_synccrash"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn replay_is_deterministic_and_uses_failure_exit_code() {
    let args = ["replay", "42", "lost-ack", "--buggy"];
    let first = run(&args);
    assert_eq!(first.status.code(), Some(1));
    assert_eq!(first.stdout, run(&args).stdout);
    assert!(String::from_utf8_lossy(&first.stdout).contains("expected=2 actual=3"));
    let fixed = run(&args[..3]);
    assert!(fixed.status.success());
    assert!(String::from_utf8_lossy(&fixed.stdout).contains("expected=2 actual=2"));
}

#[test]
fn invalid_arguments_fail_without_panicking() {
    for args in [
        &["replay", "-1", "clean"][..],
        &["replay", "0", "unknown"],
        &["sweep", "0", "0", "mixed"],
        &["sweep", "18446744073709551615", "2", "mixed"],
    ] {
        assert_eq!(run(args).status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn seed_sweep_succeeds_or_prints_a_replay_command() {
    let passing = run(&["sweep", "0", "128", "mixed"]);
    assert!(passing.status.success());
    assert!(String::from_utf8_lossy(&passing.stdout).contains("PASS: 128 seeds"));

    let failing = run(&["sweep", "42", "1", "lost-ack", "--buggy"]);
    assert_eq!(failing.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&failing.stdout).contains("synccrash replay 42 lost-ack --buggy")
    );
}
