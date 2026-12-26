//! Checks the published batch measurements and SIMD feature instructions.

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
