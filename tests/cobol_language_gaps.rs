//! COBOL declarations and replay coverage for the remaining streaming C functions.
use core::error::Error;
use std::fs;
use std::path::Path;

const FUNCTIONS: [&str; 23] = [
    "running_moments_count",
    "running_moments_kurtosis",
    "running_moments_max",
    "running_moments_min",
    "running_moments_skewness",
    "running_moments_standard_deviation",
    "running_moments_standard_error",
    "running_moments_variance",
    "running_moments_variance_population",
    "running_sketch_init",
    "running_sketch_merge",
    "running_sketch_push_array",
    "running_sketch_push_array_skipping",
    "running_sketch_quantile",
    "running_weighted_count",
    "running_weighted_init",
    "running_weighted_mean",
    "running_weighted_merge",
    "running_weighted_push",
    "running_weighted_push_array",
    "running_weighted_sum_of_weights",
    "running_weighted_variance",
    "version",
];

#[test]
fn streaming_calls_have_documentation_replays_and_no_gap() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() {
        println!("SKIPPED: COBOL sources are not shipped in the library crate");
        return Ok(());
    }
    // Given the streaming interfaces, when read, then each has a CALL form and a replay.
    let page = fs::read_to_string(root.join("cobol/README.md"))?;
    let mut replays = String::new();
    for entry in fs::read_dir(root.join("cobol/tests"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "cob") {
            replays.push_str(&fs::read_to_string(path)?);
        }
    }
    let gaps = fs::read_to_string(root.join("tools/language_gaps/cobol.txt"))?;
    for name in FUNCTIONS {
        let call = format!("CALL STATIC \"rm_stats_{name}\"");
        assert!(page.contains(&call), "undocumented COBOL call: {name}");
        assert!(replays.contains(&call), "unreplayed COBOL call: {name}");
        assert!(!gaps.lines().any(|line| line == name), "stale gap: {name}");
    }
    Ok(())
}
