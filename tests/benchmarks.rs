//! Checks the published batch measurements and SIMD feature instructions.

// Given the benchmark document, when its table is read, then every function and size
// has scalar-loop, scalar-batch and SIMD timings and a repeat command.
#[test]
fn benchmark_table_has_three_measurements_per_case() {
    let text = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    assert!(
        text.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd")
    );
    assert!(text.contains("Processor family:"));
    assert!(text.contains("Compiler:"));
    assert!(text.contains(
        "| Function | Type | Rows | Scalar loop (ms) | Scalar batch (ms) | SIMD batch (ms) |"
    ));
    let rows: Vec<_> = text
        .lines()
        .filter(|line| line.starts_with("| `"))
        .collect();
    assert_eq!(rows.len(), 18);
    for function in ["mean_batch", "weighted_mean_batch", "pearson_batch"] {
        for kind in ["f32", "f64"] {
            for size in ["64", "1000", "100000"] {
                let prefix = format!("| `{function}` | {kind} | {size} | ");
                let matching: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matching.len(), 1, "{prefix}");
                let cells: Vec<_> = matching[0].split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for cell in cells.iter().skip(4).take(3) {
                    let value: f64 = cell.parse().unwrap();
                    assert!(value.is_finite() && value > 0.0);
                }
            }
        }
    }
}

// Given README.md, when the SIMD instructions are read, then they show how to enable
// the feature and state the bit-for-bit result contract.
#[test]
fn readme_explains_simd_feature_and_same_bits() {
    let text = include_str!("../README.md");
    assert!(text.contains("features = [\"simd\"]"));
    assert!(text.contains("off by default"));
    assert!(text.contains("same bits as the scalar functions"));
    for name in [
        "mean_batch",
        "weighted_mean_batch",
        "pearson_batch",
        "AVX2",
        "NEON",
    ] {
        assert!(text.contains(name), "{name}");
    }
}
