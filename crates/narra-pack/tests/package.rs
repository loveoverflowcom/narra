//! Package rules: sections 2, 3 and 4 of the specification, and Appendix A.2.
//!
//! Each case changes one thing in a small valid package.

use std::io::{Cursor, Write};

use narra_pack::{MIMETYPE, PackError, Package};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const MANIFEST: &str = r#"{
  "metadata": { "title": "Test" },
  "readingOrder": [{
    "href": "text/vi.html", "type": "text/html", "language": "vi",
    "alternate": [{ "href": "text/en.html", "type": "text/html", "language": "en" }]
  }],
  "resources": [
    { "href": "img/01.webp", "type": "image/webp" },
    { "href": "audio/music.m4a", "type": "audio/mp4" }
  ]
}"#;
const STORY: &str = r#"{
  "version": "0.1",
  "canvas": { "w": 1080, "h": 1920 },
  "durationMs": 1000,
  "scenes": [{
    "id": "s1", "startMs": 0, "endMs": 1000,
    "image": { "src": "img/01.webp", "altRef": "s1-image" },
    "text": { "ref": "s1" }
  }],
  "audio": [{ "src": "audio/music.m4a", "startMs": 0 }]
}"#;
const BODY: &str = r#"<section id="s1"><p>Mưa<br/><em>rơi</em></p></section><p id="s1-image" hidden="hidden">Mái ngói</p>"#;

fn html(body: &str) -> String {
    format!(
        r#"<!DOCTYPE html><html lang="vi"><head><meta charset="utf-8"/><title>T</title></head><body>{body}</body></html>"#
    )
}

fn files() -> Vec<(&'static str, String)> {
    vec![
        ("audio/music.m4a", "audio".into()),
        ("img/01.webp", "image".into()),
        ("manifest.json", MANIFEST.into()),
        ("story.json", STORY.into()),
        ("text/en.html", html(BODY)),
        ("text/vi.html", html(BODY)),
    ]
}

fn package(files: Vec<(&str, String)>) -> Package {
    let mut package = Package::default();
    for (path, content) in files {
        package.insert(path, content.into_bytes()).unwrap();
    }
    package
}

/// The valid package with one file's content replaced.
fn with(path: &str, from: &str, to: &str) -> Package {
    let mut files = files();
    let (_, content) = files.iter_mut().find(|(p, _)| *p == path).unwrap();
    assert!(content.contains(from), "{path} does not contain {from:?}");
    *content = content.replace(from, to);
    package(files)
}

fn found(package: &Package) -> Vec<String> {
    let diagnostics = package.check().diagnostics;
    diagnostics
        .iter()
        .map(|d| format!("{} {}", d.code, d.location))
        .collect()
}

fn zip(entries: &[(&str, &[u8], CompressionMethod)]) -> Cursor<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content, method) in entries {
        let options = SimpleFileOptions::default().compression_method(*method);
        zip.start_file(*name, options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap()
}

#[test]
fn a_valid_package_has_no_diagnostics() {
    let checked = package(files()).check();
    assert!(checked.is_valid());
    assert_eq!(checked.diagnostics, []);
}

#[test]
fn round_trip_is_lossless_and_reproducible() {
    let package = package(files());
    let mut first = Cursor::new(Vec::new());
    package.write_to(&mut first).unwrap();
    let read = Package::read_from(&mut first).unwrap();
    assert_eq!(read, package);

    let mut second = Cursor::new(Vec::new());
    read.write_to(&mut second).unwrap();
    assert_eq!(first.get_ref(), second.get_ref());
    assert_eq!(
        &first.get_ref()[38..38 + MIMETYPE.len()],
        MIMETYPE.as_bytes()
    );
}

#[test]
fn package_diagnostics() {
    let without = |path: &str| package(files().into_iter().filter(|(p, _)| *p != path).collect());
    let extra = {
        let mut package = package(files());
        package.insert("notes.txt", Vec::new()).unwrap();
        package
    };
    let cases = [
        (without("manifest.json"), vec!["file-missing manifest.json"]),
        (without("story.json"), vec!["file-missing story.json"]),
        (
            without("text/en.html"),
            vec!["file-missing manifest.json#/readingOrder/0/alternate/0/href"],
        ),
        (
            without("img/01.webp"),
            vec!["file-missing manifest.json#/resources/0/href"],
        ),
        (extra, vec!["file-unlisted notes.txt"]),
        (
            with("manifest.json", "\"metadata\"", "\"meta\""),
            vec!["malformed manifest.json"],
        ),
        (
            with("manifest.json", "\"Test\"", "1"),
            vec!["invalid-manifest manifest.json#/metadata/title"],
        ),
        (
            with(
                "manifest.json",
                "\"language\": \"en\"",
                "\"language\": \"VI\"",
            ),
            vec!["invalid-manifest manifest.json#/readingOrder/0/alternate/0/language"],
        ),
        (
            with(
                "manifest.json",
                "\"language\": \"vi\"",
                "\"language\": [\"vi\"]",
            ),
            vec!["invalid-manifest manifest.json#/readingOrder/0/language"],
        ),
        (
            with(
                "manifest.json",
                "{ \"href\": \"img/01.webp\", \"type\": \"image/webp\" },",
                "",
            ),
            vec![
                "file-unlisted img/01.webp",
                "resource-undeclared story.json#/scenes/0/image/src",
            ],
        ),
        (
            with("manifest.json", "image/webp", "image/avif"),
            vec!["non-baseline-media story.json#/scenes/0/image/src"],
        ),
        (
            with(
                "manifest.json",
                "\"resources\": [",
                "\"resources\": [{ \"href\": \"https://example.com/a.webp\", \"type\": \"image/webp\" },",
            ),
            vec!["invalid-path manifest.json#/resources/0/href"],
        ),
        (
            with("story.json", "\"durationMs\": 1000", "\"durationMs\": 2000"),
            vec!["invalid-timeline story.json#/durationMs"],
        ),
        (
            with("text/en.html", "\"s1\"", "\"s2\""),
            vec!["text-ref-missing story.json#/scenes/0/text/ref"],
        ),
        (
            with("text/en.html", "s1-image", "other"),
            vec!["text-ref-missing story.json#/scenes/0/image/altRef"],
        ),
        (
            with("text/en.html", "<br/>", "<br>"),
            vec!["invalid-text text/en.html"],
        ),
    ];
    for (package, expected) in cases {
        assert_eq!(found(&package), expected);
    }
}

#[test]
fn unsafe_or_ambiguous_text_is_rejected() {
    let bodies = [
        "<script>alert(1)</script>",
        "<p onclick=\"alert(1)\">x</p>",
        "<p style=\"color:red\">x</p>",
        "<img src=\"https://example.com/a.png\"/>",
        "<a href=\"javascript:alert(1)\">x</a>",
        "<iframe></iframe>",
        "<!--><script>alert(1)</script>-->",
        "<?php ?>",
        "<p><![CDATA[x]]></p>",
        "<x:p xmlns:x=\"http://www.w3.org/1999/xhtml\">x</x:p>",
        "<p xml:lang=\"vi\">x</p>",
        "<p/>",
        "<p><p>x</p></p>",
        "<p>a&nbsp;b</p>",
        "<p id=\"s1\">x</p>",
        "<title>x</title>",
    ];
    for body in bodies {
        let package = with("text/en.html", BODY, &format!("{BODY}{body}"));
        assert_eq!(found(&package), ["invalid-text text/en.html"], "{body}");
    }
    let documents = [
        ("charset=\"utf-8\"", "charset=\"utf-7\""),
        ("<body>", "text<body>"),
        ("</body>", "</body><body></body>"),
        ("</head>", "text</head>"),
    ];
    for (from, to) in documents {
        let package = with("text/en.html", from, to);
        assert_eq!(found(&package), ["invalid-text text/en.html"], "{to}");
    }
    let no_doctype = with("text/en.html", "<!DOCTYPE html>", "");
    assert_eq!(found(&no_doctype), ["invalid-text text/en.html"]);
    let entities = with(
        "text/en.html",
        "<html",
        "<!DOCTYPE x [<!ENTITY a \"b\">]><html",
    );
    assert_eq!(found(&entities), ["invalid-text text/en.html"]);
}

#[test]
fn deeply_nested_text_does_not_overflow_the_stack() {
    let depth = 100_000;
    let body = "<section>".repeat(depth) + &"</section>".repeat(depth);
    let package = with("text/en.html", BODY, &format!("{BODY}{body}"));
    package.check();
}

#[test]
fn paths_are_checked() {
    let mut package = package(files());
    for path in [
        "",
        "../a",
        "/a",
        "a//b",
        "a/",
        ".hidden",
        "a\\b",
        "mưa.webp",
        "C:/a",
    ] {
        let result = package.insert(path, Vec::new());
        assert!(matches!(result, Err(PackError::InvalidPath(_))), "{path}");
    }
    for path in ["IMG/01.webp", "mimetype"] {
        let result = package.insert(path, Vec::new());
        assert!(matches!(result, Err(PackError::DuplicatePath(_))), "{path}");
    }
}

#[test]
fn containers_that_break_the_rules_are_rejected() {
    use CompressionMethod::{Deflated, Stored};
    let mime = MIMETYPE.as_bytes();

    let not_narra = [
        zip(&[("story.json", b"{}", Stored), ("mimetype", mime, Stored)]),
        zip(&[("mimetype", mime, Deflated)]),
        zip(&[("mimetype", b"application/epub+zip", Stored)]),
        Cursor::new(b"not a zip".to_vec()),
        Cursor::new(Vec::new()),
    ];
    for file in not_narra {
        let result = Package::read_from(file);
        assert!(matches!(result, Err(PackError::NotNarra)), "{result:?}");
    }

    let traversal = zip(&[("mimetype", mime, Stored), ("../evil", b"", Stored)]);
    let result = Package::read_from(traversal);
    assert!(
        matches!(result, Err(PackError::InvalidPath(_))),
        "{result:?}"
    );

    // The writer refuses duplicate names, so rename an entry in the finished file.
    let mut duplicate = zip(&[
        ("mimetype", mime, Stored),
        ("a1", b"", Stored),
        ("a2", b"", Stored),
    ]);
    for i in 0..duplicate.get_ref().len() - 1 {
        if &duplicate.get_ref()[i..i + 2] == b"a2" {
            duplicate.get_mut()[i + 1] = b'1';
        }
    }
    let result = Package::read_from(duplicate);
    assert!(
        matches!(result, Err(PackError::DuplicateEntries)),
        "{result:?}"
    );

    // Whole file stored, so flipping its content breaks only the checksum.
    let mut damaged = zip(&[("mimetype", mime, Stored), ("a", b"content", Stored)]);
    let at = damaged
        .get_ref()
        .windows(7)
        .position(|w| w == b"content")
        .unwrap();
    damaged.get_mut()[at] ^= 1;
    assert!(Package::read_from(damaged).is_err());

    let directories = zip(&[("mimetype", mime, Stored), ("img/", b"", Stored)]);
    assert_eq!(Package::read_from(directories).unwrap(), Package::default());
}
