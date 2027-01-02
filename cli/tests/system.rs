use std::fs;
use std::process::Command;

#[test]
fn system_functions_forward_arguments_and_return_child_status() {
    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().join("parent.ved");
    fs::write(
        &parent,
        r#"मान पदानि = तन्त्र_तर्काः();
वद(तन्त्र_परिवेशः("VEDIC_TANTRA_TEST"));
वद(तन्त्र_आदेशः([पदानि[०], "child script.ved", पदानि[१], पदानि[२]]));
"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("child script.ved"),
        r#"मान पदानि = तन्त्र_तर्काः();
वद(पदानि[०], पदानि[१] == "");
निर्गम(७);
"#,
    )
    .unwrap();

    let executable = env!("CARGO_BIN_EXE_vedic");
    let output = Command::new(executable)
        .current_dir(dir.path())
        .env("VEDIC_TANTRA_TEST", "परिवेशः")
        .arg(parent)
        .arg(executable)
        .arg("नमस्ते लोक")
        .arg("")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        ["परिवेशः", "नमस्ते लोक सत्य", "७"]
    );
}

#[cfg(unix)]
#[test]
fn non_unicode_arguments_report_a_usage_error() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let output = Command::new(env!("CARGO_BIN_EXE_vedic"))
        .arg("script.ved")
        .arg(OsString::from_vec(vec![0xff]))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(64));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("valid Unicode"));
}
