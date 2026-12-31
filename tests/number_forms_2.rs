//! Number forms of t tests, variance tests, sample summaries and signed ranks.

#[test]
fn assigned_lists_are_complete_and_generated() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() || !root.join("docs/number-forms").is_dir() {
        eprintln!("number form generator check skipped: repository folders absent");
        return;
    }
    for module in ["t_tests", "variance_tests", "whole_task", "wilcoxon"] {
        let text = std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .expect("module list");
        for row in text.lines().skip(1).filter(|row| !row.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {row}");
            assert!(!cells.contains(&"?"), "{module}: incomplete row {row}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason {row}");
            }
        }
    }
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .status()
        .expect("Python generator check");
    assert!(status.success());
}
