use std::fs;
use std::io::Write;
use std::process::Command;
use std::process::Stdio;

#[test]
fn filesystem_functions_work_in_scripts_and_repl() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("test.ved");
    fs::write(
        &script,
        r#"कोश_निर्माणम्("लेखाः");
कोश_लेखनम्("लेखाः/पाठः.txt", "नमस्ते");
वद(कोश_पठनम्("लेखाः/पाठः.txt"));
वद(कोश_सूची("लेखाः"));
"#,
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_vedic"))
        .current_dir(dir.path())
        .arg(&script)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        ["नमस्ते", "[पाठः.txt]"],
    );

    let mut repl = Command::new(env!("CARGO_BIN_EXE_vedic"))
        .current_dir(dir.path())
        .arg("--repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    repl.stdin
        .take()
        .unwrap()
        .write_all(
            "कोश_लोपः(\"लेखाः/पाठः.txt\");\nवद(कोश_अस्तित्वम्(\"लेखाः/पाठः.txt\"));\n#exit\n".as_bytes(),
        )
        .unwrap();
    let output = repl.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8(output.stdout).unwrap().contains("असत्य"));
    assert!(!dir.path().join("लेखाः/पाठः.txt").exists());
}
