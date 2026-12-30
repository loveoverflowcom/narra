//! Runs the `narra` binary on the example story.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const EXAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/mua-01");

fn narra(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_narra"))
        .args(args)
        .output()
        .unwrap()
}

/// An empty directory for one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_example_packs_validates_and_inspects() {
    let file = temp_dir("pack").join("mua-01.narra");
    let file = file.to_str().unwrap();

    let pack = narra(&["pack", EXAMPLE, "-o", file]);
    assert!(pack.status.success(), "{pack:?}");
    assert_eq!(pack.stderr, b"", "the example must have no warnings");
    assert!(narra(&["validate", file]).status.success());

    // The container and its source directory are the same package.
    let from_file = narra(&["inspect", file, "--at", "4300"]);
    let from_source = narra(&["inspect", EXAMPLE, "--at", "4300"]);
    assert!(from_file.status.success());
    assert_eq!(from_file.stdout, from_source.stdout);
    let state: serde_json::Value = serde_json::from_slice(&from_file.stdout).unwrap();
    assert_eq!(state["timeMs"], 4300);
}

#[test]
fn an_invalid_package_fails_and_is_not_written() {
    let dir = temp_dir("invalid");
    fs::write(dir.join("story.json"), "{}").unwrap();
    let file = dir.join("out.narra");

    let output = narra(&["pack", dir.to_str().unwrap(), "-o", file.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("error[file-missing] manifest.json"),
        "{stderr}"
    );
    assert!(stderr.contains("error[malformed] story.json#"), "{stderr}");
    assert!(!file.exists());
}

#[test]
fn text_from_a_package_cannot_control_the_terminal() {
    let dir = temp_dir("terminal");
    for file in ["img/01.webp", "text/vi.html"] {
        let to = dir.join(file);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(Path::new(EXAMPLE).join(file), to).unwrap();
    }
    let story = r#"{
        "version": "0.1", "canvas": { "w": 1, "h": 1 }, "durationMs": 1,
        "scenes": [{ "id": "s1", "startMs": 0, "endMs": 1 }],
        "mưa\u001b[2J\nerror: fake": 1
    }"#;
    let manifest = r#"{
        "metadata": { "title": "Mưa\u009b31m\u202e" },
        "readingOrder": [{ "href": "text/vi.html", "type": "text/html", "language": "vi\u007f" }],
        "resources": [{ "href": "img/01.webp", "type": "image/webp" }]
    }"#;
    fs::write(dir.join("story.json"), story).unwrap();
    fs::write(dir.join("manifest.json"), manifest).unwrap();

    let output = narra(&["inspect", dir.to_str().unwrap()]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    assert_eq!(
        stderr,
        "warning[unknown-field] story.json#/mưa\\u{1b}[2J\\nerror: fake: unknown member, ignored\n"
    );
    assert!(stdout.contains("Mưa\\u{9b}31m\\u{202e}"), "{stdout}");
    assert!(stdout.contains("vi\\u{7f}"), "{stdout}");
}
