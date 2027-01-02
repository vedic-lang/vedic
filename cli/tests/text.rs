use std::fs;
use std::process::Command;

#[test]
fn text_functions_preserve_unicode_and_report_bad_patterns() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("test.ved");
    fs::write(
        &script,
        r#"मान पदानि = अक्षर_विभाजनम्("कि🙂", "");
वद(कुल(पदानि), पदानि[१], पदानि[२]);
वद(अक्षर_परिवर्तनम्("ककक", "कक", "ख"));
वद(अक्षर_अन्वेषणम्("[०-९]+", "कक्षा १२"));
वद(अक्षर_अन्वेषणम्("क+", "ख") == न);
"#,
    )
    .unwrap();
    let cli = env!("CARGO_BIN_EXE_vedic");
    let output = Command::new(cli).arg(&script).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text.lines().collect::<Vec<_>>(),
        ["३ ि 🙂", "खक", "१२", "सत्य"]
    );

    fs::write(&script, r#"अक्षर_अन्वेषणम्("[", "क");"#).unwrap();
    let output = Command::new(cli).arg(&script).output().unwrap();
    assert_eq!(output.status.code(), Some(70));
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("अमान्यं प्रतिरूपम्"));
}
