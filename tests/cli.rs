use std::{fs, process::Command};

#[test]
fn writes_svg_and_preserves_existing_output() {
    let p = std::env::temp_dir().join(format!("sandfall-cli-{}.svg", std::process::id()));
    let _ = fs::remove_file(&p);
    let run = || Command::new(env!("CARGO_BIN_EXE_sandfall"))
        .args(["9", "200"]).arg(&p).output().unwrap();
    assert!(run().status.success());
    let original = fs::read(&p).unwrap();
    assert!(original.starts_with(b"<svg "));
    assert_eq!(run().status.code(), Some(2));
    assert_eq!(fs::read(&p).unwrap(), original);
    fs::remove_file(&p).unwrap();
}

#[test]
fn rejects_even_board() {
    let r = Command::new(env!("CARGO_BIN_EXE_sandfall")).args(["10", "3", "unused.svg"]).output().unwrap();
    assert_eq!(r.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&r.stderr).contains("odd integer"));
}
