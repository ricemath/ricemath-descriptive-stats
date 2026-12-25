//! Native side of the WebAssembly fixture replay: one `R` line per fixture row, then `END <count>`.
//!
//! Every row of the fixture files is packed as the module wants it and sent through `call`. A row
//! without an error must give `Ok`, a row with an error the error of its column; a `BadCall` is a
//! failure. Rows whose error is the workspace size (`scratch`) are not written: the module sizes
//! its own workspace, so it has no such error.
//! Line: `R`, type, function number, case, argument bits, result bits, status, detail field or `-`.
use core::fmt::Write as _;
use ricemath_descriptive_stats::Float;
use ricemath_descriptive_stats_wasm::{FUNCTION_NAMES, Fault, call};
use std::collections::HashMap;
use std::io::Write as _;
use std::process::ExitCode;

#[derive(Clone, Copy)]
enum Kind {
    Values,
    Corr,
    XyPair,
    Odds,
    WeightedQuantile,
    WeightedVariance,
    Series,
    Fit,
}
struct Spec {
    function: u32,
    args: Vec<f64>,
    error: String,
    case: String,
}

macro_rules! fixtures { ($($dir:literal / $name:literal => $kind:expr, $single:expr;)*) => {
    [$(($name, include_str!(concat!("../../tests/", $dir, "/", $name, ".tsv")), $kind, $single)),*]
}; }

fn num(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}
fn list(s: &str) -> Vec<f64> {
    if s == "-" || s.is_empty() {
        Vec::new()
    } else {
        s.split(',').map(num).collect()
    }
}
fn number_of(name: &str) -> Option<u32> {
    FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str() == Ok(name))
        .and_then(|i| u32::try_from(i).ok())
}
fn count_bits(v: f64) -> f64 {
    f64::from_bits(format!("{v}").parse::<u64>().unwrap_or(u64::MAX))
}
/// Options of a `key=value;key=value` column, in the order of the call; `-` has none.
fn series_options(s: &str) -> Vec<f64> {
    if s == "-" {
        return Vec::new();
    }
    s.split(';')
        .map(|p| num(p.split('=').nth(1).unwrap_or("")))
        .collect()
}
fn alternative(s: &str) -> f64 {
    match s {
        "less" => 1.0,
        "greater" => 2.0,
        _ => 0.0,
    }
}
fn paired(function: u32) -> bool {
    matches!(function, 0..=5 | 9 | 14..=17 | 24 | 28..=30)
}
fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|l| {
            !l.starts_with('#') && !l.starts_with("function\t") && !l.starts_with("sample\t")
        })
        .map(|l| l.split('\t').collect())
}

/// Pack the arguments as `decode` in `wasm/src/lib.rs` reads them.
fn pack(function: u32, x: &[f64], y: &[f64], options: &[f64]) -> Vec<f64> {
    if (6..=8).contains(&function) {
        let (counts, rest) = options.split_at(options.len().min(4));
        return counts
            .iter()
            .map(|v| count_bits(*v))
            .chain(rest.iter().copied())
            .collect();
    }
    let mut v = Vec::new();
    if paired(function) {
        v.push(f64::from(u32::try_from(x.len()).unwrap_or(u32::MAX)));
        v.extend_from_slice(x);
        v.extend_from_slice(y);
    } else {
        v.extend_from_slice(x);
    }
    v.extend_from_slice(options);
    v
}

fn samples() -> HashMap<String, Vec<f64>> {
    let mut out: HashMap<String, Vec<f64>> = HashMap::new();
    for f in rows(include_str!("../../tests/fixtures/samples.tsv")) {
        out.entry(f.first().copied().unwrap_or("").to_string())
            .or_default()
            .push(num(f.get(2).copied().unwrap_or("")));
    }
    out
}

fn value_spec(f: &[&str], case: String, samples: &HashMap<String, Vec<f64>>) -> Option<Spec> {
    let at = |i: usize| f.get(i).copied().unwrap_or("-");
    let function = number_of(at(0))?;
    let names = at(1).split_once('/').map_or("-", |(n, _)| n);
    let slice = |i: usize| {
        names
            .split('+')
            .filter(|s| *s != "-")
            .nth(i)
            .and_then(|n| samples.get(n))
            .cloned()
            .unwrap_or_default()
    };
    let a: Vec<f64> = (2..7)
        .filter(|&i| at(i) != "-")
        .map(|i| num(at(i)))
        .collect();
    let options: Vec<f64> = a
        .iter()
        .enumerate()
        .map(|(i, v)| {
            if (matches!(function, 25 | 26) && i == 1) || (function == 27 && i == 0) {
                v - 1.0
            } else {
                *v
            }
        })
        .collect();
    Some(Spec {
        function,
        args: pack(function, &slice(0), &slice(1), &options),
        error: at(7).to_string(),
        case,
    })
}

fn with_len(v: &[f64]) -> Vec<f64> {
    let mut out = vec![f64::from(u32::try_from(v.len()).unwrap_or(u32::MAX))];
    out.extend_from_slice(v);
    out
}
/// Value of `key` in a `key=value;key=value` column; empty when missing.
fn keyed<'a>(aux: &'a str, name: &str) -> &'a str {
    aux.split(';')
        .find_map(|p| p.strip_prefix(name).and_then(|r| r.strip_prefix('=')))
        .unwrap_or("-")
}
/// Arguments of the functions 48 to 60: slices (each but the last led by its length), then scalars.
fn extra_args(function: u32, f: &[&str], kind: Kind) -> Vec<f64> {
    let at = |i: usize| f.get(i).copied().unwrap_or("-");
    if matches!(kind, Kind::Series) {
        let (data, aux) = (list(at(1)), at(2));
        return match function {
            55 | 56 => [with_len(&data), list(keyed(aux, "edges"))].concat(),
            59 | 60 => [
                with_len(&data),
                with_len(&list(keyed(aux, "weights"))),
                list(keyed(aux, "edges")),
            ]
            .concat(),
            _ => [
                data,
                ["lo", "hi", "bins"].map(|k| num(keyed(aux, k))).to_vec(),
            ]
            .concat(),
        };
    }
    let (x, y, aux) = (list(at(1)), list(at(2)), at(3));
    match function {
        48 | 50 => [with_len(&x), y].concat(),
        49 => [with_len(&x), with_len(&y), list(aux)].concat(),
        53 => {
            let (columns, design) = aux.split_once('|').unwrap_or(("0", "-"));
            [with_len(&list(design)), y, list(columns)].concat()
        }
        _ => [with_len(&x), y, list(aux)].concat(),
    }
}

fn data_spec(kind: Kind, f: &[&str], case: String) -> Option<Spec> {
    let at = |i: usize| f.get(i).copied().unwrap_or("-");
    let function = number_of(at(0))?;
    if function >= 48 {
        let error = if matches!(kind, Kind::Fit) {
            at(4)
        } else {
            "-"
        };
        return Some(Spec {
            function,
            args: extra_args(function, f, kind),
            error: error.to_string(),
            case,
        });
    }
    let (x, y, options, error) = match kind {
        Kind::Corr => (list(at(2)), list(at(3)), vec![alternative(at(1))], at(5)),
        Kind::XyPair => (list(at(1)), list(at(2)), vec![], at(4)),
        Kind::Series => (list(at(1)), vec![], series_options(at(2)), "-"),
        Kind::Odds => (
            vec![],
            vec![],
            (1..5)
                .map(|i| num(at(i)))
                .chain(
                    (function == 8)
                        .then(|| [num(at(5)), alternative(at(6))])
                        .into_iter()
                        .flatten(),
                )
                .collect(),
            if at(7) == "ok" { "-" } else { at(7) },
        ),
        Kind::WeightedQuantile => (
            list(at(1)),
            list(at(2)),
            if function == 30 {
                vec![]
            } else {
                vec![num(at(3))]
            },
            at(4),
        ),
        _ => (list(at(1)), list(at(2)), vec![], at(3)),
    };
    Some(Spec {
        function,
        args: pack(function, &x, &y, &options),
        error: error.to_string(),
        case,
    })
}

/// A row of `tests/sverif/generated/fresh_points.tsv`; its error is not known, so it is not checked.
fn fresh_spec(f: &[&str], case: String) -> Option<Spec> {
    let at = |i: usize| f.get(i).copied().unwrap_or("-");
    let function = number_of(at(0))?;
    let options: Vec<f64> = list(at(3))
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            if (matches!(function, 25 | 26) && i == 1) || (function == 27 && i == 0) {
                v - 1.0
            } else {
                v
            }
        })
        .collect();
    Some(Spec {
        function,
        args: pack(function, &list(at(1)), &list(at(2)), &options),
        error: "?".to_string(),
        case,
    })
}

fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".to_string();
    }
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn field_text(field: &[core::ffi::c_char]) -> String {
    let text: String = field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes().into_iter().next().map_or('?', char::from))
        .collect();
    if text.is_empty() {
        "-".to_string()
    } else {
        text
    }
}
fn matches_error(error: &str, status: i32, field: &str) -> bool {
    match error {
        "?" => true,
        "-" => status == 0,
        "NoValue" => status & 0xff == 2,
        e => status & 0xff == 1 && field == e.strip_prefix("InvalidInput:").unwrap_or(e),
    }
}

fn run<T: Float>(ty: &str, s: &Spec, out: &mut String, failures: &mut Vec<String>) {
    let mut result = Vec::new();
    let (status, field) = match call::<T>(s.function, &s.args, &mut result) {
        Ok(()) => (0, "-".to_string()),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            (d.code, field_text(&d.field))
        }
        Err(Fault::BadCall(reason)) => {
            failures.push(format!("{} {ty}: bad call: {reason}", s.case));
            (100, "-".to_string())
        }
    };
    if !matches_error(&s.error, status, &field) {
        failures.push(format!(
            "{} {ty}: expected {}, got status {status} field {field}",
            s.case, s.error
        ));
    }
    let _ = writeln!(
        out,
        "R\t{ty}\t{}\t{}\t{}\t{}\t{status}\t{field}",
        s.function,
        s.case,
        hex(&s.args),
        hex(&result)
    );
}

fn main() -> ExitCode {
    let samples = samples();
    // Rows of the series and fit functions go out only with the argument `all`; the Python and
    // Perl replays know the older functions only.
    let all = std::env::args().nth(1).as_deref() == Some("all");
    let files = fixtures! {
        "fixtures"/"values" => Kind::Values, false; "fixtures"/"values_f32" => Kind::Values, true;
        "data"/"correlation_tests" => Kind::Corr, false; "data"/"correlation_tests_f32" => Kind::Corr, true;
        "data"/"hl_shift" => Kind::XyPair, false; "data"/"hl_shift_f32" => Kind::XyPair, true;
        "data"/"kendall_merge" => Kind::XyPair, false; "data"/"kendall_merge_f32" => Kind::XyPair, true;
        "data"/"odds_ratio" => Kind::Odds, false; "data"/"odds_ratio_f32" => Kind::Odds, true;
        "data"/"weighted_quantile" => Kind::WeightedQuantile, false; "data"/"weighted_quantile_f32" => Kind::WeightedQuantile, true;
        "data"/"autocorr" => Kind::Series, false; "data"/"histogram" => Kind::Series, false;
        "data"/"regression" => Kind::Fit, false;
        "data"/"weighted_variance" => Kind::WeightedVariance, false; "data"/"weighted_variance_f32" => Kind::WeightedVariance, true;
    };
    let (mut out, mut failures, mut lines) = (String::new(), Vec::new(), 0_usize);
    for (name, text, kind, single) in files {
        for (index, f) in rows(text).enumerate() {
            let case = format!("{name}:{index}");
            // Rows of functions without a wasm number (the work length helpers) are not replayed.
            if matches!(kind, Kind::Series | Kind::Fit)
                && number_of(f.first().copied().unwrap_or("")).is_none()
            {
                continue;
            }
            let spec = if matches!(kind, Kind::Values) {
                value_spec(&f, case, &samples)
            } else {
                data_spec(kind, &f, case)
            };
            let Some(spec) = spec else {
                failures.push(format!("{name}:{index}: unknown function"));
                continue;
            };
            if !all && (spec.function >= 48 || matches!(kind, Kind::Series | Kind::Fit)) {
                continue;
            }
            if spec.error.ends_with("scratch") {
                continue;
            }
            if single {
                run::<f32>("f32", &spec, &mut out, &mut failures);
            } else {
                run::<f64>("f64", &spec, &mut out, &mut failures);
            }
            lines += 1;
        }
    }
    let mut fresh = 0_usize;
    for (index, f) in rows(include_str!(
        "../../tests/sverif/generated/fresh_points.tsv"
    ))
    .enumerate()
    {
        // The constants (MAD_NORMAL, SN_NORMAL, QN_NORMAL) have no function number.
        let Some(spec) = fresh_spec(&f, format!("fresh_points:{index}")) else {
            continue;
        };
        run::<f64>("f64", &spec, &mut out, &mut failures);
        lines += 1;
        fresh += 1;
    }
    if fresh < 300 {
        failures.push(format!("fresh_points: only {fresh} rows replayed"));
    }
    let _ = writeln!(
        std::io::stderr().lock(),
        "fresh_points.tsv: {fresh} f64 rows replayed"
    );
    let _ = writeln!(out, "END {lines}");
    if !failures.is_empty() {
        let mut err = std::io::stderr().lock();
        for line in failures.iter().take(20) {
            let _ = writeln!(err, "{line}");
        }
        let _ = writeln!(err, "fixture_results: {} failed rows", failures.len());
        return ExitCode::FAILURE;
    }
    let _ = std::io::stdout().lock().write_all(out.as_bytes());
    ExitCode::SUCCESS
}
