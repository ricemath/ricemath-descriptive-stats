//! The verification follow-ups account for each finding and skipped statement.

use std::fs;
use std::path::Path;

/// Given the report's findings, each follow-up has evidence or an explicit limit.
#[test]
fn every_finding_has_evidence_or_a_reason() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/sverif");
    // Repository documents are not shipped in the crate archive.
    if !folder.is_dir() {
        println!("docs/sverif absent; repository follow-up check skipped");
        return;
    }
    let text = fs::read_to_string(folder.join("followups.md")).expect("follow-ups document");
    for id in [
        "F1",
        "F2",
        "F3",
        "F4",
        "F5",
        "F6",
        "F7",
        "F8",
        "API tool",
        "D2.20-D2.22",
        "D6.4 historical",
        "D7.7 historical",
    ] {
        let prefix = format!("| {id} |");
        let row = text.lines().find(|line| line.starts_with(&prefix));
        let row = row.unwrap_or_else(|| panic!("missing disposition for {id}"));
        let columns: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(
            matches!(columns.get(2), Some(&"repaired" | &"open")),
            "missing disposition: {row}"
        );
        assert!(
            columns.get(3).is_some_and(|proof| !proof.is_empty()),
            "missing evidence or reason: {row}"
        );
    }
}
