use std::fs;
use std::process::Command;

#[test]
fn reports_total_entropy_and_top_bytes() {
    let dir = std::env::temp_dir().join(format!("bfreq-cli-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("access.log");
    fs::write(&path, b"GET / HTTP/1.1 GET /a HTTP/1.1 ").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_bfreq"))
        .arg(&path)
        .arg("--top")
        .arg("2")
        .output()
        .unwrap();

    let _ = fs::remove_dir_all(&dir);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("bytes: 31"));
    assert!(stdout.contains("entropy:"));
    assert!(stdout.contains("top 2:"));
    assert!(stdout.contains("0x54"));
}
