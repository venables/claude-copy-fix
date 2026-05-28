//! Golden-file tests. Each subdirectory of `tests/cases/` holds an
//! `input.txt` (messy, as copied from the terminal) and an `expected.txt`
//! (what `fix` should produce). Add a new edge case by creating a new folder
//! with those two files -- no code change required.
//!
//! The fixtures are `.txt`, not `.md`, on purpose: a markdown formatter would
//! "helpfully" strip the trailing padding and re-wrap the lines we are
//! deliberately testing against.

use std::fs;
use std::path::Path;

use claude_copy_fix::{fix, Options};

#[test]
fn golden_cases() {
    let cases_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases");
    let mut entries: Vec<_> = fs::read_dir(&cases_dir)
        .expect("tests/cases directory should exist")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    entries.sort();

    assert!(
        !entries.is_empty(),
        "no golden cases found in {cases_dir:?}"
    );

    let mut failures = Vec::new();
    for case in entries {
        let name = case.file_name().unwrap().to_string_lossy().into_owned();
        let input = fs::read_to_string(case.join("input.txt"))
            .unwrap_or_else(|e| panic!("{name}: cannot read input.txt: {e}"));
        let expected = fs::read_to_string(case.join("expected.txt"))
            .unwrap_or_else(|e| panic!("{name}: cannot read expected.txt: {e}"));

        let got = fix(&input, &Options::default());
        if got != expected {
            failures.push(format!(
                "--- case '{name}' FAILED ---\n=== expected ===\n{}\n=== got ===\n{}",
                show(&expected),
                show(&got),
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "{} golden case(s) failed:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

/// Make trailing whitespace and blank lines visible in failure output.
fn show(s: &str) -> String {
    s.lines()
        .map(|l| format!("|{l}|"))
        .collect::<Vec<_>>()
        .join("\n")
}
