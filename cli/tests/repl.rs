use std::io::Write;
use std::process::Command;
use std::process::Stdio;

fn run_repl(input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vedic"))
        .arg("-r")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn repl_evaluates_lines_and_keeps_variables_between_them() {
    let output = run_repl("वद(७);\nमान क = ५;\nवद(क + १);\n#exit\n");

    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{stdout}\n{stderr}");
    assert!(stdout.contains("> ७\n"), "{stdout}");
    assert!(stdout.contains("> ६\n"), "{stdout}");
    assert!(stdout.contains("Exiting the REPL..."), "{stdout}");
}

#[test]
fn repl_recovers_after_a_runtime_dosa() {
    let output = run_repl("मान क = ५;\nवद(अज्ञात);\nवद(\"ठीक\");\nवद(क);\n#exit\n");

    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{stdout}\n{stderr}");
    assert_eq!(stderr.matches("अनुष्ठान-काले-दोषः").count(), 1, "{stderr}");
    assert!(stdout.contains("> ठीक\n"), "{stdout}");
    assert!(stdout.contains("> ५\n"), "{stdout}");
}

#[test]
fn repl_exits_cleanly_at_end_of_input() {
    let output = run_repl("वद(१);\n");

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("> १\n"), "{stdout}");
}
