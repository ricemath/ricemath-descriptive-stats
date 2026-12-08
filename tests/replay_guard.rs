//! The replay helper accepts the oracle and rejects wrong results. The accept test feeds the
//! helper the fixture values themselves (no function of the crate), so it proves that the
//! bounds of the fixtures hold for exact data, for every function of the plan. Each
//! `should_panic` test gives the helper a broken result and expects the panic with the list
//! of failed rows. The two textbook tests prove that the methods of `PLAN.md` are needed: the
//! one-pass variance and a quantile with the rounded product `n p` fail fixture rows.

mod common;

use std::collections::HashMap;

use common::Out;
use ricemath_descriptive_stats::{Error, Float, TestResult};

/// The bits of the inputs of a call: the two slices and the five arguments (every NaN has
/// the same key).
type Key = (Vec<u64>, Vec<u64>, Vec<u64>);

fn bits<T: Float>(values: &[T]) -> Vec<u64> {
    values
        .iter()
        .map(|v| {
            if v.is_nan() {
                u64::MAX
            } else {
                v.to_f64().to_bits()
            }
        })
        .collect()
}

/// The fixture result of each call of `function`: the error, or the fields and their values.
type Oracle = HashMap<Key, (String, Vec<(String, f64)>)>;

fn oracle<T: Float>(function: &str) -> Oracle {
    let samples = common::samples();
    let slice = |name: Option<&String>| -> Vec<T> {
        name.and_then(|n| samples.get(n))
            .map(|d| d.iter().map(|&v| T::from_f64(v)).collect())
            .unwrap_or_default()
    };
    let mut map = Oracle::new();
    for r in common::load::<T>()
        .into_iter()
        .filter(|r| r.function == function)
    {
        let mut args = [T::NAN; 5];
        for (slot, &v) in args.iter_mut().zip(&r.args) {
            *slot = T::from_f64(v);
        }
        let key = (
            bits(&slice(r.samples.first())),
            bits(&slice(r.samples.get(1))),
            bits(&args),
        );
        let entry = map
            .entry(key)
            .or_insert_with(|| (r.error.clone(), Vec::new()));
        entry.1.push((r.field.clone(), r.o));
    }
    map
}

const NAMES: [&str; 11] = [
    "data",
    "x",
    "y",
    "weights",
    "p",
    "proportion",
    "method",
    "table",
    "scratch",
    "order",
    "out",
];

/// The fixture answer to a call as an `Out` (or the fixture error), scaled by `factor`.
fn answer<T: Float>(map: &Oracle, key: &Key, factor: f64) -> Result<Out<T>, Error> {
    let Some((error, fields)) = map.get(key) else {
        return Err(Error::NoValue { reason: "no row" });
    };
    match error.as_str() {
        "-" => {}
        "NoValue" => return Err(Error::NoValue { reason: "fixture" }),
        e => {
            let want = e.strip_prefix("InvalidInput:").unwrap_or_default();
            let name = NAMES.iter().find(|&&n| n == want).copied().unwrap_or("?");
            return Err(Error::InvalidInput {
                name,
                reason: "fixture",
            });
        }
    }
    let get = |f: &str| fields.iter().find(|(n, _)| n == f).map(|&(_, v)| v);
    let value = |v: f64| T::from_f64(v * factor);
    if let Some(v) = get("-") {
        return Ok(Out::Value(value(v)));
    }
    if fields
        .iter()
        .any(|(n, _)| n == "p_value" || n == "statistic")
    {
        return Ok(Out::from(TestResult {
            statistic: get("statistic").map_or(T::NAN, value),
            p_value: get("p_value").map_or(T::NAN, value),
        }));
    }
    let mut out = vec![T::NAN; fields.len()];
    for (n, v) in fields {
        if let Some(slot) = n.parse::<usize>().ok().and_then(|i| out.get_mut(i)) {
            *slot = value(*v);
        }
    }
    Ok(Out::from(out))
}

fn feed<T: Float>(function: &str, factor: f64) -> (usize, usize) {
    let map = oracle::<T>(function);
    common::replay::<T, _>(function, |x, y, a| {
        answer(&map, &(bits(x), bits(y), bits(&a)), factor)
    })
}

const FUNCTIONS: [&str; 25] = [
    "sort_values",
    "median",
    "rank",
    "quantile",
    "quantile_sorted",
    "iqr",
    "mean",
    "variance",
    "skewness",
    "kurtosis",
    "weighted_mean",
    "weighted_variance",
    "trimmed_mean",
    "winsorized_mean",
    "hodges_lehmann",
    "mad",
    "mad_normal",
    "sn",
    "qn",
    "mann_whitney",
    "wilcoxon",
    "fisher_exact",
    "pearson",
    "spearman",
    "kendall_tau_b",
];

#[test]
fn the_oracle_passes_its_own_bounds() {
    for f in FUNCTIONS {
        assert!(feed::<f64>(f, 1.0).0 > 0, "{f}");
        assert!(feed::<f32>(f, 1.0).0 > 0, "{f}");
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    feed::<f64>("median", 1.0 + 1e-12);
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    feed::<f32>("quantile", 1.0 + 1e-5);
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    let map = oracle::<f64>("pearson");
    common::replay::<f64, _>("pearson", |x, y, a| {
        answer(&map, &(bits(x), bits(y), bits(&a)), 1.0).map_err(|_| Error::InvalidInput {
            name: "q",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_field() {
    let map = oracle::<f64>("mann_whitney");
    common::replay::<f64, _>("mann_whitney", |x, y, a| {
        match answer(&map, &(bits(x), bits(y), bits(&a)), 1.0)? {
            Out::Test(r) => Ok(Out::Value(r.p_value)),
            other => Ok(other),
        }
    });
}

/// The one-pass variance `(sum x^2 - n m^2) / (n - 1)` cancels for data near 1e8.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_one_pass_variance() {
    let map = oracle::<f64>("variance");
    common::replay::<f64, _>("variance", |x, y, a| {
        let exact = answer(&map, &(bits(x), bits(y), bits(&a)), 1.0)?;
        let n: f64 = x.iter().map(|_| 1.0).sum();
        if n < 2.0 {
            return Ok(exact);
        }
        let m = x.iter().sum::<f64>() / n;
        let s2 = x.iter().map(|v| v * v).sum::<f64>();
        let d = if common::bias(a[0]) == ricemath_descriptive_stats::Bias::Biased {
            n
        } else {
            n - 1.0
        };
        Ok(Out::Value((s2 - n * m * m) / d))
    });
}

/// Quantile type 1 with `j = floor(n p)` of the rounded product: `p = 0.1`, `n = 10` gives
/// `x(1)` instead of `x(2)` (the binary 0.1 is above 1/10).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_rounded_product_of_type_1() {
    let map = oracle::<f64>("quantile");
    common::replay::<f64, _>("quantile", |x, y, a| {
        let exact = answer(&map, &(bits(x), bits(y), bits(&a)), 1.0)?;
        if common::quantile_type(a[1]) != ricemath_descriptive_stats::QuantileType::Type1 {
            return Ok(exact);
        }
        let mut s = x.to_vec();
        s.sort_by(f64::total_cmp);
        let n: f64 = s.iter().map(|_| 1.0).sum();
        let h = n * a[0];
        let j = h.floor();
        let k = if h > j { j + 1.0 } else { j }.clamp(1.0, n);
        let idx = s.iter().zip(1..).find(|&(_, i)| f64::from(i) >= k);
        Ok(Out::Value(idx.map_or(f64::NAN, |(&v, _)| v)))
    });
}
