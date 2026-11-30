use std::{
    process::{Command, Output},
    time::{Duration, Instant},
};

fn caff() -> Command {
    Command::new(env!("CARGO_BIN_EXE_caff"))
}
fn run(args: &[&str]) -> Output {
    caff().args(args).output().unwrap()
}
fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn help_and_argument_errors_use_real_binary() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    for command in ["on", "for", "until", "run", "--display"] {
        assert!(help.contains(command));
    }
    for args in [
        vec!["status"],
        vec!["off"],
        vec!["run"],
        vec!["run", "echo"],
        vec!["for"],
        vec!["until"],
    ] {
        assert_eq!(run(&args).status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn invalid_inputs_fail_before_inhibition() {
    for input in ["0s", "", "23", "no", "18446744073709551616s"] {
        let output = run(&["for", input]);
        assert_eq!(output.status.code(), Some(1));
        assert!(!stderr(&output).contains("Keeping awake"));
        assert!(stderr(&output).contains("duration"));
    }
    let output = run(&["until", "25:00"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("invalid clock time"));
}

#[test]
#[cfg_attr(
    target_os = "linux",
    ignore = "requires system D-Bus and org.freedesktop.login1; CI verifies a live hold separately"
)]
fn deadline_exits_successfully_and_display_flag_is_accepted() {
    for args in [["for", "1s", "--display"], ["--display", "for", "1s"]] {
        let start = Instant::now();
        let output = run(&args);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(start.elapsed() >= Duration::from_millis(900));
        assert!(start.elapsed() < Duration::from_secs(10));
        assert!(stderr(&output).contains("Keeping awake until"));
        assert!(output.stdout.is_empty());
    }
}

#[test]
#[cfg_attr(
    target_os = "linux",
    ignore = "requires system D-Bus and org.freedesktop.login1; CI verifies a live hold separately"
)]
fn run_returns_child_exit_code_and_not_found() {
    let binary = env!("CARGO_BIN_EXE_caff");
    for (argument, code) in [("--help", 0), ("unknown-subcommand", 2)] {
        let output = run(&["run", "--display", "--", binary, argument]);
        assert_eq!(output.status.code(), Some(code), "{}", stderr(&output));
    }
    let output = run(&["run", "--", "caff-command-that-does-not-exist-581037"]);
    assert_eq!(output.status.code(), Some(127), "{}", stderr(&output));
}

#[cfg(unix)]
#[test]
#[cfg_attr(
    target_os = "linux",
    ignore = "requires system D-Bus and org.freedesktop.login1"
)]
fn unix_exit_results_and_nonexecutable() {
    assert_eq!(run(&["run", "--", "false"]).status.code(), Some(1));
    assert_eq!(
        run(&["run", "--", "sh", "-c", "exit 42"]).status.code(),
        Some(42)
    );
    assert_eq!(
        run(&["run", "--", "sh", "-c", "kill -TERM $$"])
            .status
            .code(),
        Some(143)
    );
    assert_eq!(run(&["run", "--", "/"]).status.code(), Some(126));
}

#[cfg(unix)]
#[test]
#[cfg_attr(
    target_os = "linux",
    ignore = "requires system D-Bus and org.freedesktop.login1"
)]
fn ctrl_c_reaches_child_and_parent_reports_child_result() {
    use std::{
        io::{BufRead, BufReader},
        os::unix::process::CommandExt,
        process::Stdio,
    };
    let mut child = caff()
        .args([
            "run",
            "--",
            "sh",
            "-c",
            "trap 'exit 42' INT; echo ready; while :; do sleep 1; done",
        ])
        .process_group(0)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready.trim(), "ready");
    assert!(
        Command::new("kill")
            .args(["-INT", "--", &format!("-{}", child.id())])
            .status()
            .unwrap()
            .success()
    );
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(42), "{}", stderr(&output));
}

#[cfg(unix)]
#[test]
#[cfg_attr(
    target_os = "linux",
    ignore = "requires system D-Bus and org.freedesktop.login1"
)]
fn ctrl_c_stops_on_and_until_sessions() {
    use std::{
        io::{BufRead, BufReader},
        process::Stdio,
    };
    for args in [
        vec!["on"],
        vec!["on", "--display"],
        vec!["until", "18:00", "--display"],
    ] {
        let mut child = caff().args(args).stderr(Stdio::piped()).spawn().unwrap();
        let mut ready = String::new();
        BufReader::new(child.stderr.take().unwrap())
            .read_line(&mut ready)
            .unwrap();
        assert!(ready.contains("Keeping awake"));
        assert!(
            Command::new("kill")
                .args(["-INT", &child.id().to_string()])
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(child.wait().unwrap().code(), Some(0));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn missing_system_bus_is_clear_and_does_not_start_child() {
    let output = caff()
        .env(
            "DBUS_SYSTEM_BUS_ADDRESS",
            "unix:path=/caff-missing-bus-581037",
        )
        .args(["run", "--", "sh", "-c", "echo child-started"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("could not prevent sleep"));
    assert!(output.stdout.is_empty());
    assert!(!stderr(&output).contains("Keeping awake"));
}
