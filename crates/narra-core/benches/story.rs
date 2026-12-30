//! Cost of parsing a story and of evaluating one frame. See `docs/performance.md`.

use std::{fmt::Write, hint::black_box};

use criterion::{Criterion, criterion_group, criterion_main};
use narra_core::Story;

/// A story that uses every feature in every scene.
fn story_json(scenes: u32) -> String {
    let mut json = format!(
        r#"{{"version":"0.1","canvas":{{"w":1080,"h":1920}},"durationMs":{},
        "audio":[{{"src":"audio/music.m4a","startMs":0,"gainDb":-12}}],"scenes":["#,
        scenes * 3000
    );
    for i in 0..scenes {
        let separator = if i == 0 { "" } else { "," };
        write!(
            json,
            r#"{separator}{{"id":"s{i}","startMs":{},"endMs":{},
            "image":{{"src":"img/{i}.webp","altRef":"a{i}"}},
            "motion":{{"type":"zoom","from":1,"to":1.06}},
            "fx":[{{"type":"grain","amount":0.3}}],
            "text":{{"ref":"t{i}","in":{{"type":"blur","durationMs":800}}}},
            "transition":{{"type":"dissolve","durationMs":600}}}}"#,
            i * 3000,
            (i + 1) * 3000
        )
        .unwrap();
    }
    json + "]}"
}

fn benches(c: &mut Criterion) {
    for scenes in [20, 1000] {
        let json = story_json(scenes);
        let (story, _) = Story::parse(&json).unwrap();

        c.bench_function(&format!("parse/{scenes}"), |b| {
            b.iter(|| Story::parse(black_box(&json)));
        });
        // Scattered times, so that this measures seeking and not a cached path.
        let mut t = 0;
        c.bench_function(&format!("state_at/{scenes}"), |b| {
            b.iter(|| {
                t = (t + 7_919_333) % story.duration_ms();
                black_box(story.state_at(t).time_ms)
            });
        });
    }
}

criterion_group!(story, benches);
criterion_main!(story);
