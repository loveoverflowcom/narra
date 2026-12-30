//! Checks narra-core and the JSON Schema against `fixtures/`, and the fixtures
//! against the specification. The fixture format is described in
//! `fixtures/README.md`.
//!
//! `NARRA_BLESS=1` rewrites `fixtures/expected/` from the implementation. Review
//! every changed value against the specification before committing it.

use std::{
    collections::BTreeSet,
    env, fs,
    path::{Path, PathBuf},
};

use narra_core::Story;
use serde_json::{Value, json};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Name and content of every fixture in `fixtures/<kind>/`.
fn fixtures(kind: &str) -> Vec<(String, String)> {
    let dir = root().join("fixtures").join(kind);
    let mut fixtures: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| {
            (
                path.file_stem().unwrap().to_str().unwrap().to_owned(),
                read(&path),
            )
        })
        .collect();
    fixtures.sort();
    assert!(!fixtures.is_empty(), "no fixtures in {}", dir.display());
    fixtures
}

fn expected(name: &str) -> Value {
    let path = root().join(format!("fixtures/expected/{name}.json"));
    serde_json::from_str(&read(&path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn schema_accepts(json: &str) -> bool {
    let schema = read(&root().join("schema/story-0.1.schema.json"));
    let schema = serde_json::from_str(&schema).unwrap();
    let validator = jsonschema::draft202012::new(&schema).unwrap();
    serde_json::from_str(json).is_ok_and(|document| validator.is_valid(&document))
}

/// Diagnostics without their messages, whose wording is not part of the contract.
fn summarize(diagnostics: &[narra_core::Diagnostic]) -> Value {
    diagnostics
        .iter()
        .map(|d| json!({ "severity": d.severity, "code": d.code, "location": d.location }))
        .collect()
}

/// Equality with the tolerance that section 6 of the specification allows.
fn matches(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() <= 1e-9
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| matches(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, a)| b.get(key).is_some_and(|b| matches(a, b)))
        }
        _ => a == b,
    }
}

fn blessing() -> bool {
    env::var_os("NARRA_BLESS").is_some()
}

fn check(name: &str, actual: &Value, expected: &Value) {
    if blessing() {
        let path = root().join(format!("fixtures/expected/{name}.json"));
        fs::write(path, format!("{actual:#}\n")).unwrap();
    } else {
        assert!(
            matches(actual, expected),
            "{name}\n  actual: {actual:#}\n  expected: {expected:#}"
        );
    }
}

#[test]
fn valid_stories() {
    for (name, json) in fixtures("valid") {
        let expected = expected(&name);
        let (story, warnings) = Story::parse(&json).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert!(schema_accepts(&json), "{name}: rejected by the schema");

        let states: Value = expected["states"]
            .as_array()
            .unwrap()
            .iter()
            .map(|sample| {
                let at = u32::try_from(sample["atMs"].as_u64().unwrap()).unwrap();
                json!({ "atMs": at, "state": story.state_at(at) })
            })
            .collect();
        let actual = json!({ "diagnostics": summarize(&warnings), "states": states });
        check(&name, &actual, &expected);
    }
}

#[test]
fn invalid_stories() {
    for (name, json) in fixtures("invalid") {
        let diagnostics = Story::parse(&json).expect_err(&name);
        let actual = json!({
            "diagnostics": summarize(&diagnostics),
            "schemaAccepts": schema_accepts(&json),
        });
        check(&name, &actual, &expected(&name));
    }
}

#[test]
fn every_story_diagnostic_in_the_spec_has_a_fixture() {
    if blessing() {
        return; // The other tests are rewriting the files this one reads.
    }
    let spec = read(&root().join("spec/narra-0.1.md"));
    let table = spec
        .split("### A.1")
        .nth(1)
        .unwrap()
        .split("### A.2")
        .next()
        .unwrap();
    let specified: BTreeSet<String> = table
        .lines()
        .filter_map(|line| Some(line.strip_prefix("| `")?.split('`').next()?.to_owned()))
        .collect();

    let covered: BTreeSet<String> = ["valid", "invalid"]
        .into_iter()
        .flat_map(fixtures)
        .flat_map(|(name, _)| expected(&name)["diagnostics"].as_array().unwrap().clone())
        .map(|diagnostic| diagnostic["code"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(covered, specified);
}
