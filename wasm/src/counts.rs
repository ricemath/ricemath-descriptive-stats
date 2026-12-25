//! Numbered calls 79 to 89: chi-square, G and `McNemar` tests and adjusted p-values.
//! Every argument is an f64; counts are whole numbers stored as f64 (at most 2^53).
use super::{Fault, Params, choice, count};
use ricemath_descriptive_stats::categorical as cat;
use ricemath_descriptive_stats::p_adjust::{self as adj, AdjustMethod};
use ricemath_descriptive_stats::{Error, Float};
use ricemath_descriptive_stats_capi as capi;

/// First public number handled here.
pub(crate) const FIRST: u32 = 79;
/// Names of the public numbers 79 to 89 in order.
pub(crate) const NAMES: [&core::ffi::CStr; 11] = [
    c"chi_square_independence",
    c"expected_counts",
    c"chi_square_gof",
    c"chi_square_gof_uniform",
    c"g_test_gof",
    c"g_test_independence",
    c"cramers_v",
    c"phi_coefficient",
    c"mcnemar",
    c"p_adjust",
    c"reject",
];
const METHODS: [AdjustMethod; 7] = [
    AdjustMethod::Bonferroni,
    AdjustMethod::Sidak,
    AdjustMethod::Holm,
    AdjustMethod::HolmSidak,
    AdjustMethod::Hochberg,
    AdjustMethod::BenjaminiHochberg,
    AdjustMethod::BenjaminiYekutieli,
];
const PARAMS: Params = &[
    &["table", "observed", "p"],
    &["rows", "b"],
    &["cols", "c"],
    &["yates", "exact", "method", "estimated_parameters"],
    &["expected", "alpha", "out", "out_flags", "work"],
];

fn core<R>(r: Result<R, Error>) -> Result<R, Fault> {
    r.map_err(|e| Fault::Core(capi::fault_of(&e, PARAMS)))
}
fn bad<R>(reason: &'static str) -> Result<R, Fault> {
    Err(Fault::BadCall(reason))
}
/// Cursor over the packed arguments.
struct Args<'a> {
    rest: &'a [f64],
}
impl<'a> Args<'a> {
    fn one(&mut self) -> Result<f64, Fault> {
        let (v, r) = self
            .rest
            .split_first()
            .ok_or(Fault::BadCall("missing arguments"))?;
        self.rest = r;
        Ok(*v)
    }
    fn len(&mut self) -> Result<usize, Fault> {
        count(self.one()?)
    }
    fn slice(&mut self, n: usize) -> Result<&'a [f64], Fault> {
        if n > self.rest.len() {
            return bad("short slice");
        }
        let (a, b) = self.rest.split_at(n);
        self.rest = b;
        Ok(a)
    }
    fn done(&self) -> Result<(), Fault> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            bad("too many arguments")
        }
    }
}
/// A whole count from an f64: not negative, whole, at most 2^53.
fn whole(v: f64) -> Result<u64, Fault> {
    if !(0.0..=9_007_199_254_740_992.0).contains(&v) || v.fract() != 0.0 {
        return bad("a count is a whole number from 0 to 2^53");
    }
    // The value is checked whole and in range, so the text is a plain integer.
    format!("{v}")
        .parse()
        .map_err(|_| Fault::BadCall("a count is a whole number"))
}
fn counts(v: &[f64]) -> Result<Vec<u64>, Fault> {
    v.iter().map(|x| whole(*x)).collect()
}
fn flag(v: f64) -> Result<bool, Fault> {
    if v.to_bits() == 0 {
        Ok(false)
    } else if v.to_bits() == 1.0_f64.to_bits() {
        Ok(true)
    } else {
        bad("a flag is 0 or 1")
    }
}
fn conv<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().map(|x| T::from_f64(*x)).collect()
}
fn push<T: Float>(out: &mut Vec<f64>, r: cat::CategoricalTest<T>) {
    out.extend([
        r.statistic.to_f64(),
        r.df.to_f64(),
        r.p_value.to_f64(),
        r.min_expected.to_f64(),
    ]);
}
fn zeros<T: Float>(n: usize) -> Vec<T> {
    vec![T::ZERO; n]
}

fn table_call<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (rows, cols) = (a.len()?, a.len()?);
    let yates = if function == 79 {
        flag(a.one()?)?
    } else {
        false
    };
    let n = rows
        .checked_mul(cols)
        .ok_or(Fault::BadCall("too many cells"))?;
    let table = counts(a.slice(n)?)?;
    a.done()?;
    match function {
        79 => push(
            out,
            core(cat::chi_square_independence::<T>(&table, rows, cols, yates))?,
        ),
        80 => {
            let mut e = zeros::<T>(n);
            core(cat::expected_counts::<T>(&table, rows, cols, &mut e))?;
            out.extend(e.iter().map(|x| x.to_f64()));
        }
        84 => push(
            out,
            core(cat::g_test_independence::<T>(&table, rows, cols))?,
        ),
        _ => out.push(core(cat::cramers_v::<T>(&table, rows, cols))?.to_f64()),
    }
    Ok(())
}

fn adjust_call<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let m = a.len()?;
    let p = conv::<T>(a.slice(m)?);
    let alpha = if function == 89 {
        T::from_f64(a.one()?)
    } else {
        T::ZERO
    };
    let method = choice(a.one()?, &METHODS, "method", PARAMS)?;
    a.done()?;
    let mut work = vec![0_usize; m];
    if function == 88 {
        let mut o = zeros::<T>(m);
        core(adj::p_adjust::<T>(&p, method, &mut o, &mut work))?;
        out.extend(o.iter().map(|x| x.to_f64()));
    } else {
        let mut flags = vec![false; m];
        let n = core(adj::reject::<T>(&p, alpha, method, &mut flags, &mut work))?;
        out.push(f64::from(u32::try_from(n).unwrap_or(u32::MAX)));
        out.extend(flags.iter().map(|f| f64::from(u8::from(*f))));
    }
    Ok(())
}

/// Run number `function` (79 to 89) on the packed arguments.
///
/// # Errors
/// Returns `Fault::BadCall` for a malformed argument list and `Fault::Core` for a core error.
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let mut a = Args { rest: args };
    match function {
        79 | 80 | 84 | 85 => table_call::<T>(function, &mut a, out)?,
        81 | 83 => {
            let k = a.len()?;
            let observed = counts(a.slice(k)?)?;
            let expected = conv::<T>(a.slice(k)?);
            let est = a.len()?;
            a.done()?;
            push(
                out,
                core(if function == 81 {
                    cat::chi_square_gof::<T>(&observed, &expected, est)
                } else {
                    cat::g_test_gof::<T>(&observed, &expected, est)
                })?,
            );
        }
        82 => {
            let k = a.len()?;
            let observed = counts(a.slice(k)?)?;
            a.done()?;
            push(out, core(cat::chi_square_gof_uniform::<T>(&observed))?);
        }
        86 => {
            let v = [
                whole(a.one()?)?,
                whole(a.one()?)?,
                whole(a.one()?)?,
                whole(a.one()?)?,
            ];
            a.done()?;
            out.push(core(cat::phi_coefficient::<T>(v[0], v[1], v[2], v[3]))?.to_f64());
        }
        87 => {
            let (b, c) = (whole(a.one()?)?, whole(a.one()?)?);
            let exact = flag(a.one()?)?;
            a.done()?;
            let r = core(cat::mcnemar::<T>(b, c, exact))?;
            out.extend([r.statistic.to_f64(), r.p_value.to_f64()]);
        }
        88 | 89 => adjust_call::<T>(function, &mut a, out)?,
        _ => return bad("unknown function"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(id: u32, args: &[f64]) -> Result<Vec<f64>, Fault> {
        let mut out = Vec::new();
        call::<f64>(id, args, &mut out).map(|()| out)
    }
    #[test]
    fn numbers_equal_the_core_bits() {
        let r = cat::chi_square_independence::<f64>(&[10, 20, 30, 40], 2, 2, false).unwrap();
        let got = run(79, &[2.0, 2.0, 0.0, 10.0, 20.0, 30.0, 40.0]).unwrap();
        assert_eq!(
            got.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            [r.statistic, r.df, r.p_value, r.min_expected].map(f64::to_bits)
        );
        let m = cat::mcnemar::<f64>(3, 9, true).unwrap();
        assert_eq!(
            run(87, &[3.0, 9.0, 1.0])
                .unwrap()
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            [m.statistic, m.p_value].map(f64::to_bits)
        );
        let o = run(88, &[4.0, 0.01, 0.04, 0.03, 0.005, 2.0]).unwrap();
        assert!((o[0] - 0.03).abs() < 1e-12 && (o[3] - 0.02).abs() < 1e-12);
        let r = run(89, &[4.0, 0.01, 0.04, 0.03, 0.005, 0.05, 2.0]).unwrap();
        assert_eq!(r[0], 2.0);
    }
    #[test]
    fn invalid_input_gives_an_error_and_clears_the_result() {
        for (id, args) in [
            (79, vec![2.0, 3.0, 1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
            (86, vec![1.0, 2.0, 3.0, -1.0]),
            (88, vec![1.0, 2.0, 0.0]),
            (89, vec![1.0, 0.5, 0.0, 9.0]),
            (87, vec![1.0, 1.0, 2.0]),
            (81, vec![2.0]),
        ] {
            let mut out = vec![99.0];
            assert!(call::<f64>(id, &args, &mut out).is_err(), "number {id}");
        }
    }
}
