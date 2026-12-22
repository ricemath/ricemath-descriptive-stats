//! Given fixture rows, C exports preserve core bits and errors, including concurrent calls.
#![cfg(test)]
use ricemath_descriptive_stats::{
    Alternative, Bias, Error, Float, Method, QuantileType, TieMethod, ZeroMethod,
};
use ricemath_descriptive_stats_capi as c;
use std::collections::HashMap;
use std::io::Write;

type Check<T> = Result<T, String>;
#[derive(Clone, Debug)]
struct Row {
    function: String,
    label: String,
    x: Vec<f64>,
    y: Vec<f64>,
    args: [f64; 5],
    table: [[u64; 2]; 2],
    room: Option<usize>,
    single: bool,
}
#[rustfmt::skip]
impl Row {
    fn new(function: &str, label: String, single: bool) -> Self {
        Self { function: function.into(), label, x: Vec::new(), y: Vec::new(),
            args: [0.0; 5], table: [[0; 2]; 2], room: None, single }
    }
}
fn number(s: &str) -> f64 {
    s.parse().unwrap_or(f64::NAN)
}
fn numbers(s: &str) -> Vec<f64> {
    s.split(',')
        .filter(|v| !v.is_empty() && *v != "-")
        .map(number)
        .collect()
}
fn at<'a>(fields: &[&'a str], i: usize) -> &'a str {
    fields.get(i).copied().unwrap_or("-")
}
fn integer<T: core::str::FromStr>(v: f64) -> Check<T> {
    v.to_string()
        .parse()
        .map_err(|_| format!("invalid integer {v}"))
}
fn alternative(v: i32) -> Alternative {
    match v {
        1 => Alternative::Less,
        2 => Alternative::Greater,
        _ => Alternative::TwoSided,
    }
}
fn alt_code(s: &str) -> f64 {
    match s {
        "less" => 1.0,
        "greater" => 2.0,
        _ => 0.0,
    }
}
#[rustfmt::skip]
fn rows() -> Check<Vec<Row>> {
    let mut samples: HashMap<&str, Vec<f64>> = HashMap::new();
    let mut sample_count = 0;
    for line in include_str!("../../tests/fixtures/samples.tsv").lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        samples.entry(at(&f, 0)).or_default().push(number(at(&f, 2)));
        sample_count += 1;
    }
    writeln!(std::io::stdout().lock(), "samples.tsv: {sample_count} values").map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (single, text) in [(false, include_str!("../../tests/fixtures/values.tsv")), (true, include_str!("../../tests/fixtures/values_f32.tsv"))] {
        for (i, line) in text.lines().filter(|l| !l.starts_with('#')).skip(1).enumerate() {
            let f: Vec<_> = line.split('\t').collect();
            let mut r = Row::new(at(&f, 0), format!("values f32={single} row {} {}", i + 1, at(&f, 1)), single);
            let names = at(&f, 1).split('/').next().unwrap_or("-");
            let mut slices = names.split('+').map(|n| {
                if n == "empty" || n == "-" { Ok(Vec::new()) }
                else { samples.get(n).cloned().ok_or_else(|| format!("unknown sample {n}")) }
            });
            r.x = slices.next().transpose()?.unwrap_or_default();
            r.y = slices.next().transpose()?.unwrap_or_default();
            r.args = core::array::from_fn(|j| number(at(&f, j + 2)));
            if r.function == "fisher_exact" {
                r.table = [[integer(r.args[0])?, integer(r.args[1])?], [integer(r.args[2])?, integer(r.args[3])?]];
                r.args[0] = r.args[4];
            }
            out.push(r);
        }
    }
    macro_rules! data { ($($name:literal),*) => { [$(($name, include_str!(concat!("../../tests/data/", $name, ".tsv")), include_str!(concat!("../../tests/data/", $name, "_f32.tsv")))),*] }; }
    for (name, double, single) in data!("correlation_tests", "hl_shift", "kendall_merge", "odds_ratio", "weighted_quantile", "weighted_variance") {
        for (single, text) in [(false, double), (true, single)] {
            for (i, line) in text.lines().filter(|l| !l.starts_with('#')).enumerate() {
                let f: Vec<_> = line.split('\t').collect();
                let mut r = Row::new(at(&f, 0), format!("{name} f32={single} row {}", i + 1), single);
                if name == "odds_ratio" {
                    r.table = [[at(&f, 1).parse().map_err(|_| "cell")?, at(&f, 2).parse().map_err(|_| "cell")?],
                        [at(&f, 3).parse().map_err(|_| "cell")?, at(&f, 4).parse().map_err(|_| "cell")?]];
                    r.args[0] = number(at(&f, 5)); r.args[1] = alt_code(at(&f, 6));
                } else {
                    let offset = usize::from(name == "correlation_tests");
                    r.x = numbers(at(&f, 1 + offset)); r.y = numbers(at(&f, 2 + offset));
                    if offset == 1 { r.args[0] = alt_code(at(&f, 1)); }
                    if matches!(name, "correlation_tests" | "hl_shift" | "kendall_merge") {
                        r.room = Some(at(&f, 3 + offset).parse().map_err(|_| "scratch length")?);
                    } else if name == "weighted_quantile" { r.args[0] = number(at(&f, 3)); }
                }
                out.push(r);
            }
        }
    }
    Ok(out)
}
trait Bits {
    fn bits(&self) -> Vec<u64>;
}
impl Bits for f64 {
    fn bits(&self) -> Vec<u64> {
        vec![self.to_bits()]
    }
}
impl Bits for f32 {
    fn bits(&self) -> Vec<u64> {
        vec![u64::from(self.to_bits())]
    }
}
impl<T: Bits> Bits for Vec<T> {
    fn bits(&self) -> Vec<u64> {
        self.iter().flat_map(Bits::bits).collect()
    }
}
impl<T: Bits> Bits for ricemath_descriptive_stats::TestResult<T> {
    fn bits(&self) -> Vec<u64> {
        [self.statistic.bits(), self.p_value.bits()].concat()
    }
}
impl<T: Bits> Bits for c::RmStatsTestResult<T> {
    fn bits(&self) -> Vec<u64> {
        [self.statistic.bits(), self.p_value.bits()].concat()
    }
}
impl<T: Bits> Bits for (T, T) {
    fn bits(&self) -> Vec<u64> {
        [self.0.bits(), self.1.bits()].concat()
    }
}
impl<T: Bits> Bits for c::RmStatsInterval<T> {
    fn bits(&self) -> Vec<u64> {
        [self.lower.bits(), self.upper.bits()].concat()
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Snapshot {
    code: i32,
    bits: Vec<u64>,
    detail: c::RmStatsErrorDetail,
}
fn compare(
    expected: Result<Vec<u64>, Error>,
    got: Snapshot,
    before: Vec<u64>,
    positions: &[(&str, i32)],
) -> Check<Snapshot> {
    let (code, field, bits) = match expected {
        Ok(bits) => (0, "", bits),
        Err(Error::NoValue { .. }) => (2, "", before),
        Err(Error::InvalidInput { name, .. }) => {
            let position = positions
                .iter()
                .find(|(n, _)| *n == name)
                .ok_or_else(|| format!("unmapped core error {name}"))?
                .1;
            (1 + 256 * position, name, before)
        }
        Err(e) => return Err(format!("unmapped core error {e:?}")),
    };
    let field_bytes: Vec<_> = got
        .detail
        .field
        .iter()
        .take_while(|v| **v != 0)
        .map(|v| v.to_ne_bytes()[0])
        .collect();
    if got.code != code
        || got.detail.code != code
        || got.bits != bits
        || field_bytes != field.as_bytes()
        || (code == 0 && got.detail != c::RmStatsErrorDetail::default())
    {
        return Err(format!(
            "expected code={code} field={field} bits={bits:?}; got {got:?}"
        ));
    }
    Ok(got)
}
macro_rules! c64 {
    ($a:ident, $b:ident) => {
        c::$a
    };
}
macro_rules! c32 {
    ($a:ident, $b:ident) => {
        c::$b
    };
}
// Each row binds one core function, its C twins, argument adapters and independent C error positions.
#[rustfmt::skip]
macro_rules! bindings {
    ($emit:ident, $t:ty, $select:ident) => { $emit! { $t, $select;
        (row, x, y, s, order, values, value, test, interval, a, i, table, bias, kind0, kind1, tie, zero, method1, method2);
        order::sort_values, rm_stats_sort_values, rm_stats_sort_values_f32; (&mut x) .map(|()| x.clone()); (x.as_mut_ptr(), x.len()); x; [("data", 1)];
        order::median, rm_stats_median, rm_stats_median_f32; (&mut x) ; (x.as_mut_ptr(), x.len(), &mut value); value; [("data", 1)];
        order::rank, rm_stats_rank, rm_stats_rank_f32; (&x, tie, &mut order, &mut values) .map(|()| values.clone()); (x.as_ptr(), x.len(), i[0], order.as_mut_ptr(), order.len(), values.len(), values.as_mut_ptr()); values; [("data", 1), ("order", 4), ("out", 7)];
        moments::mean, rm_stats_mean, rm_stats_mean_f32; (&x) ; (x.as_ptr(), x.len(), &mut value); value; [("data", 1)];
        moments::variance, rm_stats_variance, rm_stats_variance_f32; (&x, bias) ; (x.as_ptr(), x.len(), i[0], &mut value); value; [("data", 1)];
        moments::skewness, rm_stats_skewness, rm_stats_skewness_f32; (&x, bias) ; (x.as_ptr(), x.len(), i[0], &mut value); value; [("data", 1)];
        moments::kurtosis, rm_stats_kurtosis, rm_stats_kurtosis_f32; (&x, bias) ; (x.as_ptr(), x.len(), i[0], &mut value); value; [("data", 1)];
        moments::weighted_mean, rm_stats_weighted_mean, rm_stats_weighted_mean_f32; (&x, &y) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), &mut value); value; [("data", 1), ("weights", 3)];
        moments::weighted_variance, rm_stats_weighted_variance, rm_stats_weighted_variance_f32; (&x, &y) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), &mut value); value; [("data", 1), ("weights", 3)];
        moments::weighted_variance_frequency, rm_stats_weighted_variance_frequency, rm_stats_weighted_variance_frequency_f32; (&x, &y) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), &mut value); value; [("data", 1), ("weights", 3)];
        moments::weighted_variance_reliability, rm_stats_weighted_variance_reliability, rm_stats_weighted_variance_reliability_f32; (&x, &y) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), &mut value); value; [("data", 1), ("weights", 3)];
        location::trimmed_mean, rm_stats_trimmed_mean, rm_stats_trimmed_mean_f32; (&mut x, a[0]) ; (x.as_mut_ptr(), x.len(), a[0], &mut value); value; [("data", 1), ("proportion", 3)];
        location::winsorized_mean, rm_stats_winsorized_mean, rm_stats_winsorized_mean_f32; (&mut x, a[0]) ; (x.as_mut_ptr(), x.len(), a[0], &mut value); value; [("data", 1), ("proportion", 3)];
        location::hodges_lehmann, rm_stats_hodges_lehmann, rm_stats_hodges_lehmann_f32; (&x, &mut s) ; (x.as_ptr(), x.len(), s.as_mut_ptr(), s.len(), &mut value); value; [("data", 1), ("scratch", 3)];
        location::hodges_lehmann_shift, rm_stats_hodges_lehmann_shift, rm_stats_hodges_lehmann_shift_f32; (&x, &y, &mut s) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), s.as_mut_ptr(), s.len(), &mut value); value; [("x", 1), ("y", 3), ("scratch", 5)];
        quantile::quantile, rm_stats_quantile, rm_stats_quantile_f32; (&mut x, a[0], kind1) ; (x.as_mut_ptr(), x.len(), a[0], i[1] - 1, &mut value); value; [("data", 1), ("p", 3)];
        quantile::quantile_sorted, rm_stats_quantile_sorted, rm_stats_quantile_sorted_f32; (&x, a[0], kind1) ; (x.as_ptr(), x.len(), a[0], i[1] - 1, &mut value); value; [("data", 1), ("p", 3)];
        quantile::iqr, rm_stats_iqr, rm_stats_iqr_f32; (&mut x, kind0) ; (x.as_mut_ptr(), x.len(), i[0] - 1, &mut value); value; [("data", 1)];
        quantile::weighted_quantile, rm_stats_weighted_quantile, rm_stats_weighted_quantile_f32; (&mut x, &mut y, a[0]) ; (x.as_mut_ptr(), x.len(), y.as_mut_ptr(), y.len(), a[0], &mut value); value; [("data", 1), ("weights", 3), ("p", 5)];
        quantile::weighted_quantile_sorted, rm_stats_weighted_quantile_sorted, rm_stats_weighted_quantile_sorted_f32; (&x, &y, a[0]) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), a[0], &mut value); value; [("data", 1), ("weights", 3), ("p", 5)];
        quantile::weighted_median, rm_stats_weighted_median, rm_stats_weighted_median_f32; (&mut x, &mut y) ; (x.as_mut_ptr(), x.len(), y.as_mut_ptr(), y.len(), &mut value); value; [("data", 1), ("weights", 3), ("p", 5)];
        scale::mad, rm_stats_mad, rm_stats_mad_f32; (&mut x, &mut s) ; (x.as_mut_ptr(), x.len(), s.as_mut_ptr(), s.len(), &mut value); value; [("data", 1), ("scratch", 3)];
        scale::mad_normal, rm_stats_mad_normal, rm_stats_mad_normal_f32; (&mut x, &mut s) ; (x.as_mut_ptr(), x.len(), s.as_mut_ptr(), s.len(), &mut value); value; [("data", 1), ("scratch", 3)];
        scale::sn, rm_stats_sn, rm_stats_sn_f32; (&x, &mut s) ; (x.as_ptr(), x.len(), s.as_mut_ptr(), s.len(), &mut value); value; [("data", 1), ("scratch", 3)];
        scale::qn, rm_stats_qn, rm_stats_qn_f32; (&x, &mut s) ; (x.as_ptr(), x.len(), s.as_mut_ptr(), s.len(), &mut value); value; [("data", 1), ("scratch", 3)];
        correlation::pearson, rm_stats_pearson, rm_stats_pearson_f32; (&x, &y) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), &mut value); value; [("x", 1), ("y", 3), ("scratch", 5)];
        correlation::spearman, rm_stats_spearman, rm_stats_spearman_f32; (&x, &y, &mut s) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), s.as_mut_ptr(), s.len(), &mut value); value; [("x", 1), ("y", 3), ("scratch", 5)];
        correlation::kendall_tau_b, rm_stats_kendall_tau_b, rm_stats_kendall_tau_b_f32; (&x, &y) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), &mut value); value; [("x", 1), ("y", 3), ("scratch", 5)];
        correlation::kendall_tau_b_merge, rm_stats_kendall_tau_b_merge, rm_stats_kendall_tau_b_merge_f32; (&x, &y, &mut s) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), s.as_mut_ptr(), s.len(), &mut value); value; [("x", 1), ("y", 3), ("scratch", 5)];
        correlation::pearson_test, rm_stats_pearson_test, rm_stats_pearson_test_f32; (&x, &y, alternative(i[0])) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), i[0], &mut test); test; [("x", 1), ("y", 3), ("scratch", 6)];
        correlation::spearman_test, rm_stats_spearman_test, rm_stats_spearman_test_f32; (&x, &y, alternative(i[0]), &mut s) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), i[0], s.as_mut_ptr(), s.len(), &mut test); test; [("x", 1), ("y", 3), ("scratch", 6)];
        mann_whitney::mann_whitney, rm_stats_mann_whitney, rm_stats_mann_whitney_f32; (&x, &y, alternative(i[0]), method1, i[2] != 0, &mut s) ; (x.as_ptr(), x.len(), y.as_ptr(), y.len(), i[0], i[1], i[2], s.as_mut_ptr(), s.len(), &mut test); test; [("x", 1), ("y", 3), ("method", 6), ("scratch", 8)];
        wilcoxon::wilcoxon, rm_stats_wilcoxon, rm_stats_wilcoxon_f32; (&x, zero, alternative(i[1]), method2, i[3] != 0, &mut s) ; (x.as_ptr(), x.len(), i[0], i[1], i[2], i[3], s.as_mut_ptr(), s.len(), &mut test); test; [("data", 1), ("method", 5), ("scratch", 7)];
        fisher::fisher_exact, rm_stats_fisher_exact, rm_stats_fisher_exact_f32; (table, alternative(i[0])) ; (table.as_ptr().cast(), i[0], &mut test); test; [("table", 1)];
        fisher::fisher_conditional_odds_ratio, rm_stats_fisher_conditional_odds_ratio, rm_stats_fisher_conditional_odds_ratio_f32; (table) ; (table.as_ptr().cast(), &mut value); value; [("table", 1)];
        fisher::fisher_odds_ratio_interval, rm_stats_fisher_odds_ratio_interval, rm_stats_fisher_odds_ratio_interval_f32; (table, a[0], alternative(i[1])) ; (table.as_ptr().cast(), a[0], i[1], &mut interval); interval; [("table", 1), ("confidence", 2)];
    }};
}
#[rustfmt::skip]
macro_rules! dispatch {
    ($t:ty, $select:ident; ($row:ident, $x:ident, $y:ident, $s:ident, $order:ident, $values:ident, $value:ident, $test:ident, $interval:ident, $a:ident, $i:ident, $table:ident, $bias:ident, $kind0:ident, $kind1:ident, $tie:ident, $zero:ident, $method1:ident, $method2:ident);
        $($module:ident::$core:ident, $c64:ident, $c32:ident; ($($ca:expr),*) $(.map($map:expr))?; ($($fa:expr),*); $out:ident; [$($positions:expr),*];)*) => {
        pub(super) fn run($row: &Row) -> Check<Option<Snapshot>> {
            let $a = $row.args.map(<$t>::from_f64);
            let $i = $row.args.map(|v| integer::<i32>(v).unwrap_or(0));
            let $table = $row.table;
            let $bias = if $i[0] == 0 { Bias::Biased } else { Bias::Corrected };
            let $kind0 = QuantileType::from_number(integer($row.args[0]).unwrap_or(7)).unwrap_or(QuantileType::Type7);
            let $kind1 = QuantileType::from_number(integer($row.args[1]).unwrap_or(7)).unwrap_or(QuantileType::Type7);
            let $tie = match $i[0] { 1 => TieMethod::Min, 2 => TieMethod::Max, 3 => TieMethod::Dense, 4 => TieMethod::Ordinal, _ => TieMethod::Average };
            let $zero = match $i[0] { 1 => ZeroMethod::Pratt, 2 => ZeroMethod::Zsplit, _ => ZeroMethod::Wilcox };
            let $method1 = if $i[1] == 0 { Method::Exact } else { Method::Asymptotic };
            let $method2 = if $i[2] == 0 { Method::Exact } else { Method::Asymptotic };
            match $row.function.as_str() {
                $(stringify!($core) => {
                    let n = $row.x.len(); let m = $row.y.len();
                    let room = $row.room.unwrap_or_else(|| match stringify!($core) {
                        "mad" | "mad_normal" => n, "sn" => 2 * n, "qn" => n * n.saturating_sub(1) / 2,
                        "hodges_lehmann" => n * (n + 1) / 2, "mann_whitney" => n + m + n * m / 2 + 1,
                        "wilcoxon" => n + n * (n + 1) / 4 + 1, _ => 3 * n,
                    });
                    let fresh = || ($row.x.iter().map(|&v| <$t>::from_f64(v)).collect::<Vec<_>>(),
                        $row.y.iter().map(|&v| <$t>::from_f64(v)).collect::<Vec<_>>(), vec![<$t>::ZERO; room], vec![0_usize; n], vec![<$t>::from_f64(-123.0); n]);
                    let (mut $x, mut $y, mut $s, mut $order, mut $values) = fresh();
                    let _ = (&mut $x, &mut $y, &mut $s, &mut $order, &mut $values);
                    let expected = ricemath_descriptive_stats::$module::$core::<$t>($($ca),*) $(.map($map))?.map(|v| v.bits());
                    let (mut $x, mut $y, mut $s, mut $order, mut $values) = fresh();
                    let mut $value: $t = -123.0;
                    let mut $test = c::RmStatsTestResult { statistic: $value, p_value: $value };
                    let mut $interval = c::RmStatsInterval { lower: $value, upper: $value };
                    let before = $out.bits();
                    let mut detail = c::RmStatsErrorDetail { code: -1, ..c::RmStatsErrorDetail::default() };
                    // SAFETY: all pointers refer to distinct live buffers with their exact lengths.
                    let code = unsafe { $select!($c64, $c32)($($fa,)* &mut detail) };
                    let _ = (&mut $x, &mut $y, &mut $s, &mut $order, &mut $values, &mut $value, &mut $test, &mut $interval);
                    compare(expected, Snapshot { code, bits: $out.bits(), detail }, before, &[$($positions),*]).map(Some)
                })*
                _ => Ok(None),
            }
        }
    };
}
mod double {
    use super::*;
    bindings!(dispatch, f64, c64);
}
mod single {
    use super::*;
    bindings!(dispatch, f32, c32);
}
fn run(row: &Row) -> Check<Option<Snapshot>> {
    if row.single {
        single::run(row)
    } else {
        double::run(row)
    }
}
fn verify(rows: &[Row]) -> Check<()> {
    let mut failures = Vec::new();
    let mut counts = HashMap::new();
    for row in rows {
        let result = run(row);
        let entry = counts
            .entry(row.label.split(" row").next().unwrap_or("").to_string())
            .or_insert([0_usize; 2]);
        entry[usize::from(matches!(result, Ok(None)))] += 1;
        if let Err(e) = result {
            failures.push(format!("{} {}: {e}", row.function, row.label));
        }
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort();
    for (file, [used, skipped]) in counts {
        writeln!(
            std::io::stdout().lock(),
            "{file}: used={used} skipped={skipped}"
        )
        .map_err(|e| e.to_string())?;
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.into_iter().take(20).collect::<Vec<_>>().join("\n"))
    }
}
fn fresh_codes(function: &str, a: &[f64]) -> ([f64; 5], [[u64; 2]; 2]) {
    let mut args = [0.0; 5];
    let mut table = [[0_u64; 2]; 2];
    let cell = |v: f64| integer::<u64>(v).unwrap_or(0);
    match function {
        "fisher_exact" | "fisher_conditional_odds_ratio" | "fisher_odds_ratio_interval" => {
            table = [[cell(a[0]), cell(a[1])], [cell(a[2]), cell(a[3])]];
            if function == "fisher_exact" {
                args[0] = a[4];
            } else if function == "fisher_odds_ratio_interval" {
                args[0] = a[4];
                args[1] = a[5];
            }
        }
        _ => {
            for (slot, v) in args.iter_mut().zip(a) {
                *slot = *v;
            }
        }
    }
    (args, table)
}
/// The f64 rows of the fresh points file, as replay rows.
fn fresh_rows() -> Check<Vec<Row>> {
    let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    let mut out = Vec::new();
    for (i, line) in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .enumerate()
    {
        let f: Vec<_> = line.split('\t').collect();
        let mut r = Row::new(at(&f, 0), format!("fresh_points f64 row {}", i + 1), false);
        r.x = numbers(at(&f, 1));
        r.y = numbers(at(&f, 2));
        let (args, table) = fresh_codes(at(&f, 0), &numbers(at(&f, 3)));
        r.args = args;
        r.table = table;
        let n = r.x.len() + r.y.len();
        r.room = Some(n * n + 4 * n + 8);
        out.push(r);
    }
    Ok(out)
}
#[test]
fn fresh_points_replay() -> Check<()> {
    let rows = fresh_rows()?;
    let mut used = 0_usize;
    for row in &rows {
        if run(row)
            .map_err(|e| format!("{} {}: {e}", row.function, row.label))?
            .is_some()
        {
            used += 1;
        }
    }
    writeln!(
        std::io::stdout().lock(),
        "fresh_points.tsv: replayed {used} of {} rows",
        rows.len()
    )
    .map_err(|e| e.to_string())?;
    if used < 300 {
        return Err(format!("only {used} fresh rows replayed"));
    }
    Ok(())
}
#[test]
fn fixture_replay() -> Check<()> {
    verify(&rows()?)
}
#[test]
fn four_threads_match_serial() -> Check<()> {
    let rows: Vec<_> = rows()?
        .into_iter()
        .filter(|r| {
            matches!(
                r.function.as_str(),
                "mean" | "quantile" | "pearson_test" | "hodges_lehmann_shift"
            )
        })
        .collect();
    let serial: Vec<_> = rows.iter().map(run).collect::<Check<_>>()?;
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for thread in 0..4 {
            let (rows, serial) = (&rows, &serial);
            handles.push(scope.spawn(move || -> Check<()> {
                for repeat in 0..3 {
                    for offset in 0..rows.len() {
                        let index = (offset + thread * 17 + repeat) % rows.len();
                        let row = rows.get(index).ok_or("row index")?;
                        if run(row)? != *serial.get(index).ok_or("serial index")? {
                            return Err(format!("thread {thread} {} {}", row.function, row.label));
                        }
                    }
                }
                Ok(())
            }));
        }
        for handle in handles {
            handle.join().map_err(|_| "thread panicked")??;
        }
        Ok(())
    })
}
