//! Tests of `tools/bibliography.py --check` on a small sample tree (each failure of the check).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"A, B.\"]\ntitle = \"T\"\nyear = 1900\nchecked = \"no\"\nread_state = \"none\"\n\n[w2]\nkind = \"paper\"\nauthors = [\"C, D.\"]\ntitle = \"U\"\nyear = 1901\nchecked = \"no\"\nread_state = \"direct\"\n";
const FUNCS: &str =
    "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = []\n";
const METHOD: &str = "# Methods: m\n\n## alpha\n\nIt returns one.\n";

fn sample(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("bibliography")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    for d in [
        "src",
        "docs/bibliography",
        "docs/methods",
        "docs/pages",
        "spec",
    ] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    fs::write(
        root.join("src/lib.rs"),
        "/// Doc.\npub fn alpha() -> u8 {\n    1\n}\n",
    )
    .unwrap();
    fs::write(root.join("docs/bibliography/works.toml"), WORKS).unwrap();
    fs::write(root.join("docs/bibliography/functions.toml"), FUNCS).unwrap();
    fs::write(root.join("docs/bibliography/first-gaps.txt"), "").unwrap();
    fs::write(root.join("docs/missing-citations.txt"), "").unwrap();
    fs::write(root.join("docs/methods/m.md"), METHOD).unwrap();
    root
}

fn run(root: &PathBuf, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", flag])
        .arg(root)
        .output()
        .expect("python3");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn ready(name: &str) -> PathBuf {
    let root = sample(name);
    assert!(run(&root, "--write").0);
    root
}

fn append(path: PathBuf, text: &str) {
    let old = fs::read_to_string(&path).unwrap();
    fs::write(path, old + text).unwrap();
}

#[test]
fn sample_passes() {
    let root = ready("pass");
    let (ok, out) = run(&root, "--check");
    assert!(ok, "{out}");
}

#[test]
fn new_function_without_entry_fails_and_names_it() {
    let root = ready("noentry");
    append(root.join("src/lib.rs"), "pub fn beta() {}\n");
    let (ok, out) = run(&root, "--check");
    assert!(!ok);
    assert!(out.contains("beta: public function has no entry"), "{out}");
}

#[test]
fn incomplete_function_must_be_in_gap_list() {
    let root = ready("incomplete");
    append(
        root.join("docs/bibliography/functions.toml"),
        "\n[\"alpha2\"]\nkind = \"published\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{work = \"w1\", locator = \"missing\", read = \"none\", role = \"formula\"}]\n",
    );
    append(root.join("src/lib.rs"), "pub fn alpha2() {}\n");
    let (ok, out) = run(&root, "--check");
    assert!(!ok);
    assert!(
        out.contains("alpha2: not complete and not in docs/missing-citations.txt"),
        "{out}"
    );
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    let root = ready("firstgaps");
    append(
        root.join("docs/missing-citations.txt"),
        "alpha\tsome reason\n",
    );
    let (_, out) = run(&root, "--check");
    assert!(
        out.contains("alpha: complete function is in docs/missing-citations.txt"),
        "{out}"
    );
    assert!(
        out.contains("alpha: gap name is not in docs/bibliography/first-gaps.txt"),
        "{out}"
    );
}

#[test]
fn name_missing_in_src_fails() {
    let root = ready("nosrc");
    append(
        root.join("docs/bibliography/functions.toml"),
        "\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = []\n",
    );
    let (ok, out) = run(&root, "--check");
    assert!(!ok);
    assert!(out.contains("ghost: name does not exist in src/"), "{out}");
}

#[test]
fn ref_to_unknown_work_and_missing_via_and_locator_fail() {
    let root = ready("refs");
    let funcs = "[\"alpha\"]\nkind = \"textbook\"\nmethod = \"docs/methods/m.md#alpha\"\nrefs = [{work = \"nope\", locator = \"p 1\", read = \"direct\", role = \"formula\"}, {work = \"w2\", locator = \"missing\", read = \"direct\", role = \"formula\"}, {work = \"w2\", locator = \"p 2\", read = \"via\", role = \"formula\"}]\n";
    fs::write(root.join("docs/bibliography/functions.toml"), funcs).unwrap();
    let (ok, out) = run(&root, "--check");
    assert!(!ok);
    assert!(out.contains("ref names work 'nope'"), "{out}");
    assert!(out.contains("needs a locator"), "{out}");
    assert!(out.contains("write 'via'"), "{out}");
}

#[test]
fn missing_heading_fails() {
    let root = ready("heading");
    fs::write(root.join("docs/methods/m.md"), "# Methods: m\n").unwrap();
    let (ok, out) = run(&root, "--check");
    assert!(!ok);
    assert!(
        out.contains("alpha: method section 'docs/methods/m.md#alpha' is missing"),
        "{out}"
    );
}

#[test]
fn check_writes_the_files_that_are_not_in_git() {
    let root = ready("differs");
    let page = root.join("docs/pages/bibliography.md");
    let good = fs::read_to_string(&page).unwrap();
    append(page.clone(), "hand edit\n");
    let (ok, out) = run(&root, "--check");
    assert!(ok, "{out}");
    assert_eq!(fs::read_to_string(&page).unwrap(), good);
    fs::remove_file(&page).unwrap();
    assert!(run(&root, "--check").0);
    assert!(page.is_file());
}

#[test]
fn spec_citation_may_not_say_more_than_the_register() {
    let root = ready("spec");
    fs::write(
        root.join("spec/s.yaml"),
        "citations:\n  - source: \"X\"\n    work: w1\n    locator: \"p 1\"\n    read: direct\n",
    )
    .unwrap();
    let (ok, out) = run(&root, "--check");
    assert!(!ok);
    assert!(
        out.contains("says read direct; the register says none"),
        "{out}"
    );
}
