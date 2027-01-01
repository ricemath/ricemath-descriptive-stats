//! The exact input numbers through the public types, and the tool that writes the `_f32` and `_ratio` forms.

mod tool_present;

use ricemath_descriptive_stats::{ExactNumber, Fraction};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

#[test]
fn csharp_generator_defers_only_forms_with_a_plain_declaration() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("csharp/generate.py").is_file()
        || !tool_present::tool_present("python3", "--version")
    {
        return;
    }
    let script = r"
import runpy
module = runpy.run_path('csharp/generate.py')
prototypes = module['prototypes']
current = {name for name, _, _ in prototypes()}
assert len(current) == 200, len(current)
assert 'kaplan_meier_interval' in current
assert 'kaplan_meier_interval_f32' in current
assert 'kaplan_meier_interval_ratio' not in current
assert 'kaplan_meier_interval_i64' not in current
prototypes.__globals__['HEADER'] = '''
int32_t rm_stats_probe(double x, double* out); /* plain */
int32_t rm_stats_probe_f32(float x, float* out); /* existing single */
int32_t rm_stats_probe_ratio(rm_ratio x, double* out); /* deferred ratio */
int32_t rm_stats_probe_i64(int64_t x, double* out); /* deferred integer */
int32_t rm_stats_orphan_ratio(rm_ratio x, double* out); /* no plain function */
int32_t rm_stats_probe_batch(rm_future x, double* out); /* unknown type */
'''
found = prototypes()
assert {name for name, _, _ in found} == {
    'probe', 'probe_f32', 'orphan_ratio', 'probe_batch'
}
for name, params, doc in found:
    if name not in {'orphan_ratio', 'probe_batch'}:
        continue
    try:
        module['Fn'](name, params, doc).native()
    except KeyError as error:
        assert error.args[0] in {'rm_ratio', 'rm_future'}, error
    else:
        raise AssertionError('unknown C types must remain errors: ' + name)
";
    let run = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn php_generator_records_deferred_forms_and_keeps_orphans_visible() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_php.py").is_file()
        || !tool_present::tool_present("python3", "--version")
    {
        return;
    }
    let script = r"
import runpy
module = runpy.run_path('tools/gen_php.py')
is_form = module['is_number_form']
names = {'rm_stats_probe', 'rm_stats_probe_ratio', 'rm_stats_probe_i64',
         'rm_stats_orphan_ratio', 'rm_stats_probe_batch'}
assert is_form('rm_stats_probe_ratio', names)
assert is_form('rm_stats_probe_i64', names)
assert not is_form('rm_stats_orphan_ratio', names)
assert not is_form('rm_stats_probe_batch', names)
outputs = module['outputs']()
root = module['ROOT']
reasons = outputs[root / 'php/not-in-this-package.tsv']
page = outputs[root / 'php/README.md']
assert 'rm_stats_kaplan_meier_interval_ratio\t' in reasons
assert 'rm_stats_kaplan_meier_interval_i64\t' in reasons
for line in reasons.splitlines():
    if line.startswith('#'):
        continue
    name, reason = line.split('\t')
    assert reason == 'the forms of this language come with its own task'
    assert '`' + name + '`' in page
";
    let run = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() || !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}
