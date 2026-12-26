//! Replay the generated fixtures and write a deterministic JSON agreement report.
//! An optional output path replaces the default `docs/validation-report.json`.
use core::error::Error as StdError;
use core::fmt::Write as _;
use ricemath_descriptive_stats::{
    Alternative::{self, Greater, Less, TwoSided},
    Bias::{Biased, Corrected},
    Error, Float,
    Method::{self, Asymptotic, Exact},
    QuantileType,
    TieMethod::{Average, Dense, Max, Min, Ordinal},
    ZeroMethod::{Pratt, Wilcox, Zsplit},
};
use std::collections::BTreeMap;
use std::{fs, path::Path};

type Fallible<T> = Result<T, Box<dyn StdError>>;
type Samples = BTreeMap<String, Vec<f64>>;

#[derive(Default)]
struct Agreement {
    error_rows: usize,
    errors_matched: usize,
    max_error: f64,
    route_x_rows: usize,
    value_rows: usize,
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|s| !s.starts_with('#')).skip(1)
}

fn samples(root: &Path) -> Fallible<Samples> {
    let mut samples = Samples::new();
    samples.insert("empty".into(), Vec::new());
    for line in lines(&fs::read_to_string(root.join("samples.tsv"))?) {
        let [name, index, value]: [&str; 3] = line
            .split('\t')
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "bad sample row")?;
        let sample = samples.entry(name.into()).or_default();
        assert_eq!(index.parse::<usize>()?, sample.len());
        sample.push(value.parse()?);
    }
    Ok(samples)
}
fn integer<T: Float, N: core::str::FromStr>(v: T) -> Fallible<N>
where
    N::Err: StdError + 'static,
{
    Ok(v.to_f64().to_string().parse()?)
}
fn option<T: Float, V: Copy, const N: usize>(v: T, choices: [V; N]) -> Fallible<V> {
    choices
        .get(integer::<_, usize>(v)?)
        .copied()
        .ok_or_else(|| "bad option code".into())
}
fn alternative<T: Float>(v: T) -> Fallible<Alternative> {
    option(v, [TwoSided, Less, Greater])
}
fn method<T: Float>(v: T) -> Fallible<Method> {
    option(v, [Exact, Asymptotic])
}

fn call_test<T: Float>(
    name: &str,
    x: &[T],
    y: &[T],
    a: [T; 5],
    scratch: &mut [T],
) -> Fallible<Result<Vec<T>, Error>> {
    use ricemath_descriptive_stats as stats;
    let test = match name {
        "mann_whitney" => stats::mann_whitney(
            x,
            y,
            alternative(a[0])?,
            method(a[1])?,
            a[2] == T::ONE,
            scratch,
        ),
        "wilcoxon" => {
            let zero = option(a[0], [Wilcox, Pratt, Zsplit])?;
            stats::wilcoxon(
                x,
                zero,
                alternative(a[1])?,
                method(a[2])?,
                a[3] == T::ONE,
                scratch,
            )
        }
        "fisher_exact" => stats::fisher_exact(
            [
                [integer(a[0])?, integer(a[1])?],
                [integer(a[2])?, integer(a[3])?],
            ],
            alternative(a[4])?,
        ),
        _ => return Err(format!("unknown function {name}").into()),
    };
    Ok(test.map(|r| vec![r.statistic, r.p_value]))
}

fn call<T: Float>(name: &str, x: &mut [T], y: &[T], a: [T; 5]) -> Fallible<Result<Vec<T>, Error>> {
    use ricemath_descriptive_stats as stats;
    let n = x.len();
    let mut scratch = vec![
        T::ZERO;
        (n * (n + 1) / 2 + 1)
            .max(n + y.len())
            .max(n * y.len() / 2 + 1)
            .max(3 * n)
    ];
    let bias = || option(a[0], [Biased, Corrected]);
    let kind = |v| -> Fallible<QuantileType> {
        QuantileType::from_number(integer(v)?).ok_or_else(|| "bad quantile type".into())
    };
    let result = match name {
        "sort_values" => return Ok(stats::sort_values(x).map(|()| x.to_vec())),
        "rank" => {
            let tie = option(a[0], [Average, Min, Max, Dense, Ordinal])?;
            let mut out = vec![T::ZERO; n];
            return Ok(stats::rank(x, tie, &mut vec![0; n], &mut out).map(|()| out));
        }
        "median" => stats::median(x),
        "quantile" => stats::quantile(x, a[0], kind(a[1])?),
        "quantile_sorted" => stats::quantile_sorted(x, a[0], kind(a[1])?),
        "iqr" => stats::iqr(x, kind(a[0])?),
        "mean" => stats::mean(x),
        "variance" => stats::variance(x, bias()?),
        "skewness" => stats::skewness(x, bias()?),
        "kurtosis" => stats::kurtosis(x, bias()?),
        "weighted_mean" => stats::weighted_mean(x, y),
        "weighted_variance" => stats::weighted_variance(x, y),
        "trimmed_mean" => stats::trimmed_mean(x, a[0]),
        "winsorized_mean" => stats::winsorized_mean(x, a[0]),
        "hodges_lehmann" => stats::hodges_lehmann(x, &mut scratch),
        "mad" => stats::mad(x, &mut scratch),
        "mad_normal" => stats::mad_normal(x, &mut scratch),
        "sn" => stats::sn(x, &mut scratch),
        "qn" => stats::qn(x, &mut scratch),
        "pearson" => stats::pearson(x, y),
        "spearman" => stats::spearman(x, y, &mut scratch),
        "kendall_tau_b" => stats::kendall_tau_b(x, y),
        _ => return call_test(name, x, y, a, &mut scratch),
    };
    Ok(result.map(|v| vec![v]))
}

fn check<T: Float>(fields: [&str; 13], samples: &Samples, report: &mut Agreement) -> Fallible<()> {
    let [
        function,
        variant,
        input @ ..,
        error,
        oracle,
        _,
        scale,
        k,
        route_x,
    ] = fields;
    let (names, field) = variant.split_once('/').ok_or("bad variant")?;
    let mut data = names.split('+').map(|name| -> Fallible<Vec<T>> {
        if name == "-" {
            return Ok(Vec::new());
        }
        Ok(samples
            .get(name)
            .ok_or("unknown sample")?
            .iter()
            .map(|&v| T::from_f64(v))
            .collect())
    });
    let mut x = data.next().transpose()?.unwrap_or_default();
    let y = data.next().transpose()?.unwrap_or_default();
    let mut args = [T::NAN; 5];
    for (slot, text) in args.iter_mut().zip(input) {
        if text != "-" {
            *slot = T::from_f64(text.parse()?);
        }
    }
    let got = call(function, &mut x, &y, args)?;
    if error != "-" {
        report.error_rows += 1;
        let matches = match got {
            Err(Error::InvalidInput { name, .. }) => {
                error.strip_prefix("InvalidInput:") == Some(name)
            }
            Err(Error::NoValue { .. }) => error == "NoValue",
            _ => false,
        };
        report.errors_matched += usize::from(matches);
        assert!(matches, "{function} {variant}: expected {error}");
        return Ok(());
    }
    report.value_rows += 1;
    let index = match field {
        "-" | "statistic" => 0,
        "p_value" => 1,
        _ => field.parse()?,
    };
    let got = got?;
    let value = got.get(index).ok_or("missing result field")?.to_f64();
    let oracle: f64 = oracle.parse()?;
    let unit = T::EPSILON.to_f64() * scale.parse::<f64>()?;
    let bound = k.parse::<f64>()? * unit;
    let error = (value - oracle).abs();
    assert!(
        error <= bound,
        "{function} {variant} args={args:?}: error {error:e}, bound {bound:e}"
    );
    if unit > 0.0 {
        report.max_error = report.max_error.max(error / unit);
    }
    if route_x != "-" {
        report.route_x_rows += 1;
        let reference: f64 = route_x.parse()?;
        assert!(
            (value - reference).abs() <= bound + (reference - oracle).abs(),
            "{function} {variant}: route X"
        );
    }
    Ok(())
}

fn replay<T: Float>(
    root: &Path,
    file: &str,
    samples: &Samples,
    report: &mut BTreeMap<String, Agreement>,
    kind: &str,
) -> Fallible<()> {
    for line in lines(&fs::read_to_string(root.join(file))?) {
        let fields: [&str; 13] = line
            .split('\t')
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "bad value row")?;
        let key = format!("{}.{kind}", fields[0]);
        check::<T>(fields, samples, report.entry(key).or_default())?;
    }
    Ok(())
}

/// Replay of the reference files of the functions added after the first release.
#[expect(
    clippy::indexing_slicing,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::too_many_lines,
    reason = "stays: 1300 lines of indexed report rows; a rewrite of 330 sites is out of one row and a bad row must stop the run"
)]
mod more {
    use super::{Agreement, Fallible};
    use ricemath_descriptive_stats::{
        Alternative::{Greater, Less, TwoSided},
        Error, Float,
    };
    use std::collections::BTreeMap;
    use std::{fs, path::Path};

    pub(super) type Table = BTreeMap<String, Agreement>;

    impl Agreement {
        /// Compare one value. `scale` is the size the unit of the error is taken against
        /// (the error is reported in multiples of `eps * scale`); `bound` is the absolute limit
        /// that the test of the function uses.
        fn near(&mut self, got: f64, want: f64, scale: f64, bound: f64, eps: f64, what: &str) {
            let error = (got - want).abs();
            assert!(error <= bound, "{what}: got {got}, want {want}");
            if scale > 0.0 && eps > 0.0 {
                self.max_error = self.max_error.max(error / (eps * scale));
            }
        }
        /// Compare with the relative rule `|got - want| <= tol * max(|want|, floor)`.
        fn rel(&mut self, got: f64, want: f64, tol: f64, floor: f64, eps: f64, what: &str) {
            let scale = want.abs().max(floor);
            self.near(got, want, scale, tol * scale, eps, what);
        }
    }

    fn entry<'a>(table: &'a mut Table, name: &str, kind: &str) -> &'a mut Agreement {
        let a = table.entry(format!("{name}.{kind}")).or_default();
        a.value_rows += 1;
        a
    }

    fn tsv(path: &Path) -> Fallible<Vec<Vec<String>>> {
        Ok(fs::read_to_string(path)?
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.split('\t').map(str::to_owned).collect())
            .collect())
    }

    fn list<T: Float>(text: &str) -> Fallible<Vec<T>> {
        if text == "-" || text.is_empty() {
            return Ok(Vec::new());
        }
        text.split(',')
            .map(|v| Ok(T::from_f64(v.parse()?)))
            .collect()
    }
    fn list64(text: &str) -> Fallible<Vec<f64>> {
        list::<f64>(text)
    }
    fn groups64(text: &str) -> Fallible<Vec<Vec<f64>>> {
        text.split(';').map(list64).collect()
    }
    fn num(text: &str) -> Fallible<f64> {
        Ok(text.parse()?)
    }
    fn counts(text: &str) -> Fallible<Vec<u64>> {
        text.split(',').map(|v| Ok(v.parse()?)).collect()
    }

    fn anova_rows(fixtures: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats as stats;
        let eps = f64::EPSILON;
        for r in tsv(&fixtures.join("anova.tsv"))? {
            let got = match r[0].as_str() {
                "anova_one_way" => {
                    let data = groups64(&r[1])?;
                    let refs: Vec<&[f64]> = data.iter().map(Vec::as_slice).collect();
                    stats::anova_one_way(&refs)?
                }
                "anova_one_way_from_summary" => {
                    let parts: Vec<&str> = r[1].split(';').collect();
                    let n: Vec<usize> = counts(parts[0])?.iter().map(|&v| v as usize).collect();
                    stats::anova_one_way_from_summary(&n, &list64(parts[1])?, &list64(parts[2])?)?
                }
                _ => continue,
            };
            let a = entry(table, &r[0], "f64");
            a.rel(got.ss_between, num(&r[2])?, 1e-11, 0.0, eps, &r[1]);
            a.rel(got.ss_within, num(&r[3])?, 1e-11, 0.0, eps, &r[1]);
            a.rel(got.f, num(&r[4])?, 1e-11, 0.0, eps, &r[1]);
            a.rel(got.p_value, num(&r[5])?, 1e-9, 0.0, eps, &r[1]);
        }
        Ok(())
    }

    fn autocorr_rows<T: Float>(
        data: &Path,
        rel: f64,
        kind: &str,
        table: &mut Table,
    ) -> Fallible<()> {
        use ricemath_descriptive_stats::autocorr as ac;
        type Series<T> = fn(&[T], usize, &mut [T]) -> Result<(), Error>;
        let eps = T::EPSILON.to_f64();
        for r in tsv(&data.join("autocorr.tsv"))? {
            let f: Series<T> = match r[0].as_str() {
                "autocovariance_biased" => ac::autocovariance_biased,
                "autocovariance_unbiased" => ac::autocovariance_unbiased,
                "autocorrelation_biased" => ac::autocorrelation_biased,
                "autocorrelation_unbiased" => ac::autocorrelation_unbiased,
                _ => continue,
            };
            let lag: usize = r[2].strip_prefix("max_lag=").ok_or("lag")?.parse()?;
            let mut out = vec![T::ZERO; lag + 1];
            f(&list(&r[1])?, lag, &mut out)?;
            let a = entry(table, &r[0], kind);
            for (g, w) in out.iter().zip(list64(&r[3])?) {
                a.rel(g.to_f64(), w, rel, 1.0, eps, &r[0]);
            }
        }
        Ok(())
    }

    fn categorical_rows(fixtures: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats::categorical as c;
        let eps = f64::EPSILON;
        let split = |a: &str| -> Fallible<(usize, usize, Vec<u64>)> {
            let v = counts(a)?;
            Ok((v[0] as usize, v[1] as usize, v[2..].to_vec()))
        };
        for r in tsv(&fixtures.join("categorical.tsv"))? {
            let (name, got) = match r[0].as_str() {
                "indep" => {
                    let (nr, nc, rest) = split(&r[1])?;
                    let (yates, t) = (rest[rest.len() - 1] == 1, &rest[..rest.len() - 1]);
                    (
                        "chi_square_independence",
                        c::chi_square_independence::<f64>(t, nr, nc, yates)?,
                    )
                }
                "gindep" => {
                    let (nr, nc, t) = split(&r[1])?;
                    (
                        "g_test_independence",
                        c::g_test_independence::<f64>(&t, nr, nc)?,
                    )
                }
                "gof" | "ggof" => {
                    let p: Vec<&str> = r[1].split(';').collect();
                    let (par, o, e) = (p[0].parse()?, counts(p[1])?, list64(p[2])?);
                    if r[0] == "gof" {
                        ("chi_square_gof", c::chi_square_gof::<f64>(&o, &e, par)?)
                    } else {
                        ("g_test_gof", c::g_test_gof::<f64>(&o, &e, par)?)
                    }
                }
                "cramer" => {
                    let (nr, nc, t) = split(&r[1])?;
                    let v = c::cramers_v::<f64>(&t, nr, nc)?;
                    entry(table, "cramers_v", "f64").rel(v, num(&r[2])?, 1e-12, 1e-300, eps, &r[1]);
                    continue;
                }
                _ => continue,
            };
            let a = entry(table, name, "f64");
            a.rel(got.statistic, num(&r[2])?, 1e-12, 1e-300, eps, &r[1]);
            a.rel(got.p_value, num(&r[4])?, 1e-10, 1e-300, eps, &r[1]);
        }
        Ok(())
    }

    fn variance_rows(fixtures: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats as stats;
        let eps = f64::EPSILON;
        for r in tsv(&fixtures.join("variance_tests.tsv"))? {
            if r[0] == "kind" {
                continue;
            }
            let data = groups64(&r[2])?;
            let refs: Vec<&[f64]> = data.iter().map(Vec::as_slice).collect();
            match r[0].as_str() {
                "levene" if r[1] == "median" => {
                    let mut work = vec![0.0; data.iter().map(Vec::len).sum()];
                    let got = stats::brown_forsythe(&refs, &mut work)?;
                    entry(table, "brown_forsythe", "f64").rel(
                        got.statistic,
                        num(&r[3])?,
                        1e-11,
                        1e-300,
                        eps,
                        &r[2],
                    );
                }
                "bartlett" => {
                    let got = stats::bartlett(&refs)?;
                    let a = entry(table, "bartlett", "f64");
                    a.rel(got.statistic, num(&r[3])?, 1e-11, 1e-300, eps, &r[2]);
                    a.rel(got.p, num(&r[6])?, 1e-9, 1e-300, eps, &r[2]);
                    let n: Vec<usize> = data.iter().map(Vec::len).collect();
                    let v: Vec<f64> = data
                        .iter()
                        .map(|g| {
                            let m = g.iter().sum::<f64>() / g.len() as f64;
                            g.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (g.len() - 1) as f64
                        })
                        .collect();
                    let s = stats::bartlett_from_summary(&n, &v)?;
                    entry(table, "bartlett_from_summary", "f64").rel(
                        s.statistic,
                        num(&r[3])?,
                        1e-10,
                        1e-300,
                        eps,
                        &r[2],
                    );
                }
                "ftest" => {
                    let got = stats::f_test_variances(&data[0], &data[1])?;
                    let a = entry(table, "f_test_variances", "f64");
                    a.rel(got.statistic, num(&r[3])?, 1e-11, 1e-300, eps, &r[2]);
                    a.rel(got.p_less, num(&r[6])?, 1e-9, 1e-300, eps, &r[2]);
                    a.rel(got.p_greater, num(&r[7])?, 1e-9, 1e-300, eps, &r[2]);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn hl_rows<T: Float>(text: &str, kind: &str, table: &mut Table) -> Fallible<()> {
        let eps = T::EPSILON.to_f64();
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            let (x, y) = (list::<T>(f[1])?, list::<T>(f[2])?);
            let got = ricemath_descriptive_stats::hodges_lehmann_shift(
                &x,
                &y,
                &mut vec![T::ZERO; f[3].parse()?],
            );
            let a = table
                .entry(format!("hodges_lehmann_shift.{kind}"))
                .or_default();
            if f[4] == "-" {
                a.value_rows += 1;
                let (oracle, scale, k) = (num(f[5])?, num(f[6])?, num(f[7])?);
                a.near(got?.to_f64(), oracle, scale, k * eps * scale, eps, line);
            } else {
                a.error_rows += 1;
                let ok = match got {
                    Err(Error::InvalidInput { name, .. }) => f[4] == format!("InvalidInput:{name}"),
                    Err(Error::NoValue { .. }) => f[4] == "NoValue",
                    _ => false,
                };
                a.errors_matched += usize::from(ok);
                assert!(ok, "{line}");
            }
        }
        Ok(())
    }

    fn fisher_rows<T: Float>(text: &str, kind: &str, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats::fisher as fi;
        let eps = T::EPSILON.to_f64();
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            let t = [
                [f[1].parse()?, f[2].parse()?],
                [f[3].parse()?, f[4].parse()?],
            ];
            let alt = match f[6] {
                "less" => Less,
                "greater" => Greater,
                _ => TwoSided,
            };
            let estimate = f[0] == "fisher_conditional_odds_ratio";
            let got = if estimate {
                fi::fisher_conditional_odds_ratio::<T>(t).map(|v| (v, T::NAN))
            } else {
                fi::fisher_odds_ratio_interval(t, T::from_f64(num(f[5])?), alt)
            };
            let a = table.entry(format!("{}.{kind}", f[0])).or_default();
            if f[7] == "ok" {
                a.value_rows += 1;
                let (l, u) = got?;
                let mut one = |g: T, o: &str, s: &str, x: &str| -> Fallible<()> {
                    let (o, s, x) = (num(o)?, num(s)?, num(x)?);
                    let g = g.to_f64();
                    if o.is_finite() {
                        let bound = 64.0 * eps * s;
                        a.near(g, o, s, bound, eps, line);
                        assert!((g - x).abs() <= bound + (o - x).abs(), "{line}: route X");
                        a.route_x_rows += 1;
                    } else {
                        assert!(
                            g.to_bits() == o.to_bits() || (g.is_nan() && o.is_nan()),
                            "{line}"
                        );
                    }
                    Ok(())
                };
                one(l, f[8], f[9], f[12])?;
                if !estimate {
                    one(u, f[10], f[11], f[13])?;
                }
            } else {
                a.error_rows += 1;
                let ok = matches!(got, Err(Error::InvalidInput { name, .. }) if name == f[7]);
                a.errors_matched += usize::from(ok);
                assert!(ok, "{line}");
            }
        }
        Ok(())
    }

    fn t_rows(data: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats as stats;
        for r in tsv(&data.join("t_tests.tsv"))? {
            if r[0] != "cohen_d" && r[0] != "hedges_g" {
                continue;
            }
            let (x, y) = (list64(&r[1])?, list64(&r[2])?);
            let got = if r[0] == "cohen_d" {
                stats::cohen_d(&x, &y)?
            } else {
                stats::hedges_g(&x, &y)?
            };
            entry(table, &r[0], "f64").rel(got, num(&r[6])?, 1e-12, 0.0, f64::EPSILON, &r[1]);
        }
        Ok(())
    }

    fn ad_rows(fixtures: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats as stats;
        for r in tsv(&fixtures.join("ecdf_tests.tsv"))? {
            if r[0] != "ad_sf" {
                continue;
            }
            let (copies, x, want) = (r[1].parse()?, num(&r[2])?, num(&r[3])?);
            let a = entry(table, "anderson_darling_sf", "f64");
            a.near(
                stats::ecdf_tests::anderson_darling_sf(x, copies)?,
                want,
                1.0,
                1e-8,
                f64::EPSILON,
                &r[2],
            );
            let a = entry(table, "anderson_darling_sf_at", "f64");
            a.near(
                stats::ecdf_tests::anderson_darling_sf_at(x, copies, 0.5)?,
                want,
                1.0,
                1e-8,
                f64::EPSILON,
                &r[2],
            );
        }
        Ok(())
    }

    fn censored_rows(fixtures: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats as stats;
        use ricemath_descriptive_stats::Censoring;
        let eps = f64::EPSILON;
        let rows = tsv(&fixtures.join("censored.tsv"))?;
        let pairs = |s: &str| -> Fallible<(Vec<f64>, Vec<bool>)> {
            let mut out = (Vec::new(), Vec::new());
            for p in s.split(',') {
                let (v, f) = p.split_once(':').ok_or("pair")?;
                out.0.push(v.parse()?);
                out.1.push(f == "1");
            }
            Ok(out)
        };
        let cens = |s: &str| {
            if s.starts_with("left") {
                Censoring::Left
            } else {
                Censoring::Right
            }
        };
        let field = |case: &str, kind: &str, name: &str| -> Fallible<f64> {
            let r = rows
                .iter()
                .find(|r| r[0] == kind && r[1] == case && r[5] == name)
                .ok_or("field")?;
            num(&r[6])
        };
        let mut seen: Vec<(String, String)> = Vec::new();
        for r in rows.iter().filter(|r| r[0] == "km" || r[0] == "gk") {
            if seen.contains(&(r[0].clone(), r[1].clone())) {
                continue;
            }
            seen.push((r[0].clone(), r[1].clone()));
            let tol = |a: f64, b: f64| 1e-13 * (1.0 + b.abs()) + 0.0 * a;
            if r[0] == "km" {
                let (v, d) = pairs(&r[3])?;
                let c = cens(&r[2]);
                let n = v.len();
                let (mut o, mut ov, mut of, mut va) =
                    (vec![0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
                let k = stats::kaplan_meier(&v, &d, c, &mut o, &mut ov, &mut of, &mut va)?;
                let a = entry(table, "kaplan_meier", "f64");
                for j in 0..k.steps {
                    let (wc, wv) = (
                        field(&r[1], "km", &format!("cdf[{j}]"))?,
                        field(&r[1], "km", &format!("var[{j}]"))?,
                    );
                    a.near(
                        ov[j],
                        field(&r[1], "km", &format!("value[{j}]"))?,
                        1.0,
                        0.0,
                        eps,
                        &r[1],
                    );
                    a.near(of[j], wc, 1.0 + wc.abs(), tol(of[j], wc), eps, &r[1]);
                    a.near(va[j], wv, 1.0 + wv.abs(), tol(va[j], wv), eps, &r[1]);
                }
                let wb = field(&r[1], "km", "below")?;
                a.near(
                    k.below_first,
                    wb,
                    1.0 + wb.abs(),
                    tol(k.below_first, wb),
                    eps,
                    &r[1],
                );
                let at = entry(table, "kaplan_meier_at", "f64");
                for j in 0..k.steps {
                    let want = field(&r[1], "km", &format!("cdf[{j}]"))?;
                    let got = stats::kaplan_meier_at(
                        ov[j],
                        &ov[..k.steps],
                        &of[..k.steps],
                        k.below_first,
                    )?;
                    at.near(got, want, 1.0 + want.abs(), tol(got, want), eps, &r[1]);
                }
            } else {
                let (x, xd) = pairs(&r[3])?;
                let (y, yd) = pairs(&r[4])?;
                let (xc, yc) = r[2].split_once('|').ok_or("options")?;
                let run =
                    |alt| stats::generalized_kendall(&x, &xd, cens(xc), &y, &yd, cens(yc), alt);
                let t = run(TwoSided)?;
                let a = entry(table, "generalized_kendall", "f64");
                for (got, name, bound) in [
                    (t.score, "score", 1e-13),
                    (t.variance, "variance", 1e-13),
                    (t.tau, "tau", 1e-13),
                    (t.statistic, "statistic", 1e-13),
                    (t.p_value, "p_two", 1e-12),
                    (run(Less)?.p_value, "p_less", 1e-12),
                    (run(Greater)?.p_value, "p_greater", 1e-12),
                ] {
                    let w = field(&r[1], "gk", name)?;
                    a.near(got, w, 1.0 + w.abs(), bound * (1.0 + w.abs()), eps, &r[1]);
                }
            }
        }
        Ok(())
    }

    /// Histogram rows: `rel` is the relative tolerance of the test, counts are exact.
    fn histogram_rows<T: Float>(
        data: &Path,
        rel: f64,
        kind: &str,
        table: &mut Table,
    ) -> Fallible<()> {
        use ricemath_descriptive_stats::histogram as h;
        let eps = T::EPSILON.to_f64();
        for r in tsv(&data.join("histogram.tsv"))? {
            if r.len() < 4 {
                continue;
            }
            let aux: BTreeMap<&str, &str> = r[2]
                .split(';')
                .filter_map(|kv| kv.split_once('='))
                .collect();
            let get = |k: &str| -> Fallible<Vec<T>> { list(aux.get(k).ok_or("aux key")?) };
            let one = |k: &str| -> Fallible<T> { Ok(get(k)?[0]) };
            let bins = || -> Fallible<usize> { Ok(aux.get("bins").ok_or("bins")?.parse()?) };
            let d = list::<T>(&r[1])?;
            let want = list64(&r[3])?;
            let (got, exact): (Vec<f64>, bool) = match r[0].as_str() {
                "histogram_counts" => {
                    let e = get("edges")?;
                    let mut c = vec![0_usize; e.len() - 1];
                    let inside = h::histogram_counts(&d, &e, &mut c)?;
                    (c.iter().chain([&inside]).map(|&v| v as f64).collect(), true)
                }
                "histogram_density" => {
                    let e = get("edges")?;
                    let (mut c, mut out) = (vec![0_usize; e.len() - 1], vec![T::ZERO; e.len() - 1]);
                    h::histogram_density(&d, &e, &mut c, &mut out)?;
                    (out.iter().map(|v| v.to_f64()).collect(), false)
                }
                "histogram_equal_counts" => {
                    let mut c = vec![0_usize; bins()?];
                    let inside =
                        h::histogram_equal_counts(&d, one("lo")?, one("hi")?, bins()?, &mut c)?;
                    (c.iter().chain([&inside]).map(|&v| v as f64).collect(), true)
                }
                "histogram_equal_density" => {
                    let (mut c, mut out) = (vec![0_usize; bins()?], vec![T::ZERO; bins()?]);
                    h::histogram_equal_density(
                        &d,
                        one("lo")?,
                        one("hi")?,
                        bins()?,
                        &mut c,
                        &mut out,
                    )?;
                    (out.iter().map(|v| v.to_f64()).collect(), false)
                }
                "histogram_weighted" => {
                    let e = get("edges")?;
                    let mut sums = vec![T::ZERO; e.len() - 1];
                    let t = h::histogram_weighted(&d, &get("weights")?, &e, &mut sums)?;
                    (sums.iter().chain([&t]).map(|v| v.to_f64()).collect(), false)
                }
                "histogram_weighted_density" => {
                    let e = get("edges")?;
                    let mut out = vec![T::ZERO; e.len() - 1];
                    h::histogram_weighted_density(&d, &get("weights")?, &e, &mut out)?;
                    (out.iter().map(|v| v.to_f64()).collect(), false)
                }
                "bin_width_sturges" => (vec![h::bin_width_sturges(&d)?.to_f64()], false),
                "bin_width_scott" => (vec![h::bin_width_scott(&d)?.to_f64()], false),
                "bin_width_freedman_diaconis" => (
                    vec![h::bin_width_freedman_diaconis(&mut d.clone())?.to_f64()],
                    false,
                ),
                "kde_gaussian" => (
                    vec![h::kde_gaussian(&d, one("bandwidth")?, one("at")?)?.to_f64()],
                    false,
                ),
                "kde_gaussian_cdf" => (
                    vec![h::kde_gaussian_cdf(&d, one("bandwidth")?, one("at")?)?.to_f64()],
                    false,
                ),
                "bandwidth_scott" => (vec![h::bandwidth_scott(&d)?.to_f64()], false),
                "bandwidth_silverman" => (vec![h::bandwidth_silverman(&d)?.to_f64()], false),
                _ => continue,
            };
            assert_eq!(got.len(), want.len(), "{}: length", r[0]);
            let a = entry(table, &r[0], kind);
            for (g, w) in got.iter().zip(&want) {
                if exact {
                    assert_eq!(g, w, "{}: counts are exact", r[0]);
                } else {
                    a.rel(*g, *w, rel, 1.0, eps, &r[0]);
                }
            }
        }
        Ok(())
    }

    fn error_row<V>(table: &mut Table, name: &str, kind: &str, got: &Result<V, Error>, want: &str) {
        let label = match got {
            Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
            Err(Error::NoValue { .. }) => "NoValue".to_owned(),
            _ => "unexpected result".to_owned(),
        };
        let a = table.entry(format!("{name}.{kind}")).or_default();
        a.error_rows += 1;
        a.errors_matched += usize::from(label == want);
        assert_eq!(label, want, "{name}: error row");
    }

    /// Rows with the shape `function, data, weights, [p,] error, oracle, scale, k, x`.
    fn weighted_rows<T: Float>(
        text: &str,
        kind: &str,
        has_p: bool,
        table: &mut Table,
    ) -> Fallible<()> {
        use ricemath_descriptive_stats::{moments, quantile};
        let eps = T::EPSILON.to_f64();
        for r in tsv_text(text) {
            let (mut x, mut w) = (list::<T>(&r[1])?, list::<T>(&r[2])?);
            let at = usize::from(has_p);
            let p = if has_p {
                T::from_f64(num(&r[3])?)
            } else {
                T::NAN
            };
            let name = r[0].as_str();
            let got = match name {
                "weighted_quantile" => quantile::weighted_quantile(&mut x, &mut w, p),
                "weighted_quantile_sorted" => quantile::weighted_quantile_sorted(&x, &w, p),
                "weighted_median" => quantile::weighted_median(&mut x, &mut w),
                "weighted_variance_frequency" => moments::weighted_variance_frequency(&x, &w),
                "weighted_variance_reliability" => moments::weighted_variance_reliability(&x, &w),
                _ => continue,
            };
            if r[3 + at] != "-" {
                error_row(table, name, kind, &got, &r[3 + at]);
                continue;
            }
            let (oracle, scale, k) = (num(&r[4 + at])?, num(&r[5 + at])?, num(&r[6 + at])?);
            entry(table, name, kind).near(
                got?.to_f64(),
                oracle,
                scale,
                k * eps * scale,
                eps,
                &r[1],
            );
        }
        Ok(())
    }

    fn tsv_text(text: &str) -> Vec<Vec<String>> {
        text.lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.split('\t').map(str::to_owned).collect())
            .collect()
    }

    fn t_summary(s: &str) -> Fallible<(f64, f64, usize)> {
        let p: Vec<&str> = s.split(',').collect();
        Ok((p[0].parse()?, p[1].parse()?, p[2].parse()?))
    }

    fn t_check(
        table: &mut Table,
        name: &str,
        got: &ricemath_descriptive_stats::TTestResult<f64>,
        f: &[String],
    ) -> Fallible<()> {
        let v: Vec<f64> = f.iter().map(|s| s.parse()).collect::<Result<_, _>>()?;
        let eps = f64::EPSILON;
        let hw = (v[8] - v[7]) / 2.0;
        let scale = v[5].abs() + hw;
        let a = entry(table, name, "f64");
        let t = |want: f64, floor: f64| want.abs().max(floor);
        a.near(
            got.statistic,
            v[0],
            t(v[0], 1e-3),
            1e-12 * t(v[0], 1e-3),
            eps,
            name,
        );
        a.near(got.df, v[1], v[1].abs(), 1e-12 * v[1].abs(), eps, name);
        a.near(
            got.p_two_sided,
            v[2],
            v[2].abs(),
            1e-10 * v[2].abs(),
            eps,
            name,
        );
        a.near(got.p_less, v[3], v[3].abs(), 1e-10 * v[3].abs(), eps, name);
        a.near(
            got.p_greater,
            v[4],
            v[4].abs(),
            1e-10 * v[4].abs(),
            eps,
            name,
        );
        a.near(got.estimate, v[5], scale, 1e-10 * scale, eps, name);
        a.near(
            got.standard_error,
            v[6],
            v[6].abs(),
            1e-10 * v[6].abs(),
            eps,
            name,
        );
        a.near(got.ci_low, v[7], scale, 1e-10 * scale, eps, name);
        a.near(got.ci_high, v[8], scale, 1e-10 * scale, eps, name);
        Ok(())
    }

    fn t_test_rows(data: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats::{self as stats, Variances};
        for r in tsv(&data.join("t_tests.tsv"))? {
            let (mu0, conf): (f64, f64) = (num(&r[3])?, num(&r[5])?);
            let v = if r[4] == "welch" {
                Variances::Welch
            } else {
                Variances::Pooled
            };
            let rest = &r[6..];
            let got = match r[0].as_str() {
                "t_test_one_sample" => stats::t_test_one_sample(&list64(&r[1])?, mu0, conf)?,
                "t_test_paired" => stats::t_test_paired(&list64(&r[1])?, &list64(&r[2])?, conf)?,
                "t_test_two_sample" => {
                    stats::t_test_two_sample(&list64(&r[1])?, &list64(&r[2])?, v, conf)?
                }
                "t_test_one_sample_from_summary" => {
                    let (m, sd, n) = t_summary(&r[1])?;
                    stats::t_test_one_sample_from_summary(m, sd, n, mu0, conf)?
                }
                "t_test_two_sample_from_summary" => {
                    let ((m1, s1, n1), (m2, s2, n2)) = (t_summary(&r[1])?, t_summary(&r[2])?);
                    stats::t_test_two_sample_from_summary(m1, s1, n1, m2, s2, n2, v, conf)?
                }
                _ => continue,
            };
            t_check(table, &r[0], &got, rest)?;
        }
        Ok(())
    }

    /// Rows of `regression.tsv`: `function, x, y, aux, error, name:o:scale:k;...`.
    fn regression_rows<T: Float>(text: &str, kind: &str, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats::regression as rg;
        let eps = T::EPSILON.to_f64();
        for r in tsv_text(text) {
            let (x, y) = (list::<T>(&r[1])?, list::<T>(&r[2])?);
            let parts: Vec<&str> = r[3].split([',', '|']).collect();
            let at = |i: usize| {
                parts
                    .get(i)
                    .and_then(|v| v.parse::<f64>().ok())
                    .unwrap_or(f64::NAN)
            };
            let degree = parts
                .first()
                .and_then(|d| d.parse::<usize>().ok())
                .unwrap_or(0);
            let line = |f: &rg::LineFit<T>| {
                vec![
                    ("slope", f.slope),
                    ("intercept", f.intercept),
                    ("slope_se", f.slope_se),
                    ("intercept_se", f.intercept_se),
                    ("covariance", f.covariance),
                    ("r_squared", f.r_squared),
                    ("residual_sd", f.residual_sd),
                    ("t_slope", f.t_slope),
                    ("p_slope", f.p_slope),
                    ("df", f.df),
                ]
            };
            let qr = |s: &rg::FitSummary<T>, c: &[T], se: &[T]| {
                let names = [
                    ("c0", "se0"),
                    ("c1", "se1"),
                    ("c2", "se2"),
                    ("c3", "se3"),
                    ("c4", "se4"),
                ];
                let mut out = Vec::new();
                for (i, (a, b)) in names.iter().enumerate().take(c.len()) {
                    out.push((*a, c[i]));
                    out.push((*b, se[i]));
                }
                out.extend([
                    ("r_squared", s.r_squared),
                    ("residual_sd", s.residual_sd),
                    ("df", s.df),
                ]);
                out
            };
            let name = r[0].as_str();
            let got: Result<Vec<(&str, T)>, Error> = match name {
                "linear_fit" => rg::linear_fit(&x, &y).map(|f| line(&f)),
                "linear_fit_weighted" => {
                    rg::linear_fit_weighted(&x, &y, &list::<T>(&r[3])?).map(|f| line(&f))
                }
                "linear_fit_origin" => rg::linear_fit_origin(&x, &y).map(|f| {
                    vec![
                        ("slope", f.slope),
                        ("slope_se", f.slope_se),
                        ("r_squared", f.r_squared),
                        ("residual_sd", f.residual_sd),
                        ("t_slope", f.t_slope),
                        ("p_slope", f.p_slope),
                        ("df", f.df),
                    ]
                }),
                "linear_band" => rg::linear_band(&x, &y, T::from_f64(at(0)), T::from_f64(at(1)))
                    .map(|b| {
                        vec![
                            ("estimate", b.estimate),
                            ("conf_lower", b.conf_lower),
                            ("conf_upper", b.conf_upper),
                            ("pred_lower", b.pred_lower),
                            ("pred_upper", b.pred_upper),
                        ]
                    }),
                "poly_fit" => {
                    let p = degree + 1;
                    let mut work = vec![T::ZERO; rg::fit_work_len(x.len(), p)];
                    let (mut c, mut se) = (vec![T::ZERO; p], vec![T::ZERO; p]);
                    rg::poly_fit(
                        &x,
                        &y,
                        degree,
                        T::from_f64(at(1)),
                        &mut work,
                        &mut c,
                        &mut se,
                    )
                    .map(|s| qr(&s, &c, &se))
                }
                "multi_fit" => {
                    let (cols, flat) = r[3].split_once('|').unwrap_or(("0", "-"));
                    let p = cols.parse::<usize>().unwrap_or(0);
                    let design = list::<T>(flat)?;
                    let mut work = vec![T::ZERO; rg::fit_work_len(y.len(), p)];
                    let (mut c, mut se) = (vec![T::ZERO; p], vec![T::ZERO; p]);
                    rg::multi_fit(&design, p, &y, &mut work, &mut c, &mut se)
                        .map(|s| qr(&s, &c, &se))
                }
                "theil_sen" => {
                    let mut work = vec![T::ZERO; rg::theil_sen_work_len(x.len())];
                    rg::theil_sen(&x, &y, T::from_f64(at(0)), &mut work).map(|t| {
                        vec![
                            ("slope", t.slope),
                            ("intercept", t.intercept),
                            ("slope_lower", t.slope_lower),
                            ("slope_upper", t.slope_upper),
                        ]
                    })
                }
                _ => continue,
            };
            if r[4] != "-" {
                error_row(table, name, kind, &got, &r[4]);
                continue;
            }
            let out = got?;
            let a = entry(table, name, kind);
            for item in r[5].split(';') {
                let q: Vec<&str> = item.split(':').collect();
                let (o, scale, k) = (num(q[1])?, num(q[2])?, num(q[3])?);
                let v = out.iter().find(|(n, _)| *n == q[0]).ok_or("output name")?.1;
                a.near(v.to_f64(), o, scale, k * eps * scale, eps, name);
            }
        }
        Ok(())
    }

    fn correlation_rows<T: Float>(text: &str, kind: &str, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats::correlation as c;
        let eps = T::EPSILON.to_f64();
        for r in tsv_text(text) {
            let (x, y) = (list::<T>(&r[2])?, list::<T>(&r[3])?);
            let alt = match r[1].as_str() {
                "less" => Less,
                "greater" => Greater,
                _ => TwoSided,
            };
            let name = r[0].as_str();
            let got = match name {
                "pearson_test" => c::pearson_test(&x, &y, alt),
                "spearman_test" => c::spearman_test(&x, &y, alt, &mut vec![T::ZERO; r[4].parse()?]),
                _ => continue,
            };
            if r[5] != "-" {
                let want = if r[5] == "NoValue" {
                    r[5].clone()
                } else {
                    format!("InvalidInput:{}", r[5])
                };
                error_row(table, name, kind, &got, &want);
                continue;
            }
            let got = got?;
            let (scale, k) = (num(&r[8])?, num(&r[9])?);
            let a = entry(table, name, kind);
            a.near(
                got.p_value.to_f64(),
                T::from_f64(num(&r[7])?).to_f64(),
                scale,
                k * eps * scale,
                eps,
                name,
            );
            a.near(
                got.statistic.to_f64(),
                num(&r[6])?,
                1.0,
                64.0 * eps,
                eps,
                name,
            );
        }
        Ok(())
    }

    fn kendall_merge_rows<T: Float>(text: &str, kind: &str, table: &mut Table) -> Fallible<()> {
        let eps = T::EPSILON.to_f64();
        for r in tsv_text(text) {
            let (x, y) = (list::<T>(&r[1])?, list::<T>(&r[2])?);
            let mut scratch = vec![T::NAN; r[3].parse()?];
            let got =
                ricemath_descriptive_stats::correlation::kendall_tau_b_merge(&x, &y, &mut scratch);
            if r[4] != "-" {
                error_row(table, &r[0], kind, &got, &r[4]);
                continue;
            }
            let (oracle, scale, k) = (num(&r[5])?, num(&r[6])?, num(&r[7])?);
            entry(table, &r[0], kind).near(
                got?.to_f64(),
                oracle,
                scale,
                k * eps * scale,
                eps,
                &r[1],
            );
        }
        Ok(())
    }

    /// Rows of `p_adjust_cases.tsv`: `P` lists, `R` rejection sets and `H` exact adjusted values.
    fn p_adjust_rows(fixtures: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats::{AdjustMethod as M, p_adjust, reject};
        let method = |name: &str| -> Fallible<M> {
            Ok(match name {
                "bonferroni" => M::Bonferroni,
                "sidak" => M::Sidak,
                "holm" => M::Holm,
                "holm_sidak" => M::HolmSidak,
                "hochberg" => M::Hochberg,
                "bh" => M::BenjaminiHochberg,
                "by" => M::BenjaminiYekutieli,
                _ => return Err("unknown method".into()),
            })
        };
        let parse = |t: &str| -> Fallible<Vec<f64>> {
            t.split_whitespace().map(|v| Ok(v.parse()?)).collect()
        };
        let eps = f64::EPSILON;
        let mut lists: Vec<Vec<f64>> = Vec::new();
        for f in tsv(&fixtures.join("p_adjust_cases.tsv"))? {
            match f[0].as_str() {
                "P" => lists.push(parse(&f[2])?),
                "R" => {
                    let p = &lists[f[1].parse::<usize>()?];
                    let (m, alpha) = (method(&f[2])?, num(&f[3])?);
                    let want: Vec<bool> = f[4].bytes().map(|b| b == b'1').collect();
                    let (mut adj, mut work) = (vec![0.0; p.len()], vec![0_usize; p.len()]);
                    p_adjust(p, m, &mut adj, &mut work)?;
                    let set: Vec<bool> = adj.iter().map(|&a| a <= alpha).collect();
                    assert_eq!(set, want, "p_adjust set {}", f[2]);
                    let mut flags = vec![false; p.len()];
                    let count = reject(p, alpha, m, &mut flags, &mut work)?;
                    assert_eq!(flags, want, "reject set {}", f[2]);
                    assert_eq!(count, want.iter().filter(|&&b| b).count());
                    entry(table, "p_adjust", "f64");
                    entry(table, "reject", "f64");
                }
                "H" => {
                    let p = [0.01_f64, 0.04, 0.03, 0.005];
                    let (mut out, mut work) = ([0.0; 4], [0_usize; 4]);
                    p_adjust(&p, method(&f[1])?, &mut out, &mut work)?;
                    let a = entry(table, "p_adjust", "f64");
                    for (g, w) in out.iter().zip(parse(&f[2])?) {
                        a.near(*g, w, 1.0, 1e-12, eps, &f[1]);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Mean, interval and log-rank rows of `censored.tsv`, and the exact Kolmogorov rows.
    fn censored_more_rows(fixtures: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats::{self as stats, CensoredWeight, Censoring};
        let eps = f64::EPSILON;
        let rows = tsv(&fixtures.join("censored.tsv"))?;
        let pairs = |s: &str| -> Fallible<(Vec<f64>, Vec<bool>)> {
            let mut out = (Vec::new(), Vec::new());
            for p in s.split(',') {
                let (v, f) = p.split_once(':').ok_or("pair")?;
                out.0.push(v.parse()?);
                out.1.push(f == "1");
            }
            Ok(out)
        };
        let cens = |s: &str| {
            if s.starts_with("left") {
                Censoring::Left
            } else {
                Censoring::Right
            }
        };
        let field = |kind: &str, r: &[String], name: &str| -> Fallible<f64> {
            let q = rows
                .iter()
                .find(|q| q[0] == kind && q[1] == r[1] && q[2] == r[2] && q[5] == name)
                .ok_or("field")?;
            num(&q[6])
        };
        let mut seen: Vec<String> = Vec::new();
        for r in rows.iter().filter(|r| r[0] == "km") {
            if seen.contains(&r[1]) {
                continue;
            }
            seen.push(r[1].clone());
            let (v, d) = pairs(&r[3])?;
            let mut o = vec![0; v.len()];
            let m = stats::kaplan_meier_mean(&v, &d, cens(&r[2]), &mut o)?;
            let a = entry(table, "kaplan_meier_mean", "f64");
            for (got, name) in [(m.mean, "mean"), (m.variance, "mean_var")] {
                let w = field("km", r, name)?;
                a.near(got, w, 1.0 + w.abs(), 1e-13 * (1.0 + w.abs()), eps, &r[1]);
            }
            assert_eq!(
                m.restricted,
                field("km", r, "restricted")? > 0.5,
                "{}",
                r[1]
            );
        }
        for r in rows.iter().filter(|r| r[0] == "iv") {
            let (c, level) = r[2].split_once('|').ok_or("options")?;
            let i = stats::kaplan_meier_interval(num(&r[3])?, num(&r[4])?, cens(c), num(level)?)?;
            let w = num(&r[6])?;
            let got = if r[5] == "low" { i.low } else { i.high };
            entry(table, "kaplan_meier_interval", "f64").near(
                got,
                w,
                1.0 + w.abs(),
                1e-12 * (1.0 + w.abs()),
                eps,
                &r[1],
            );
        }
        for r in rows.iter().filter(|r| r[0] == "lr" && r[5] == "score") {
            let (x, xd) = pairs(&r[3])?;
            let (y, yd) = pairs(&r[4])?;
            let weight = if r[2].ends_with("gehan") {
                CensoredWeight::Gehan
            } else {
                CensoredWeight::Logrank
            };
            let run = |alt| {
                stats::logrank_test(
                    &x,
                    &xd,
                    &y,
                    &yd,
                    cens(&r[2]),
                    weight,
                    alt,
                    &mut vec![0; x.len() + y.len()],
                )
            };
            let t = run(TwoSided)?;
            let a = entry(table, "logrank_test", "f64");
            for (got, name, bound) in [
                (t.score, "score", 1e-13),
                (t.variance, "variance", 1e-13),
                (t.statistic, "statistic", 1e-13),
                (t.p_value, "p_two", 1e-12),
                (run(Less)?.p_value, "p_less", 1e-12),
                (run(Greater)?.p_value, "p_greater", 1e-12),
            ] {
                let w = field("lr", r, name)?;
                a.near(got, w, 1.0 + w.abs(), bound * (1.0 + w.abs()), eps, &r[1]);
            }
        }
        for r in tsv(&fixtures.join("ecdf_tests.tsv"))? {
            if r[0] != "ks_volume" {
                continue;
            }
            let n: usize = r[1].parse()?;
            let (a, b) = r[2].split_once('/').ok_or("fraction")?;
            let d = num(a)? / num(b)?;
            let mut scratch = vec![0.0_f64; stats::ecdf_tests::ks_one_sample_work_len(n)];
            let p = stats::ecdf_tests::kolmogorov_exact_sf(n, d, &mut scratch)?;
            entry(table, "kolmogorov_exact_sf", "f64").near(
                1.0 - p,
                num(&r[3])?,
                1.0,
                1e-12,
                eps,
                &r[2],
            );
        }
        Ok(())
    }

    /// Rows of the Kruskal-Wallis, Ljung-Box, `McNemar`, phi and Levene functions.
    fn test_rows(fixtures: &Path, data: &Path, table: &mut Table) -> Fallible<()> {
        use ricemath_descriptive_stats::{self as stats, categorical as c, variance_tests::Centre};
        let eps = f64::EPSILON;
        for r in tsv(&fixtures.join("anova.tsv"))? {
            if r[0] != "kruskal_wallis" {
                continue;
            }
            let g = groups64(&r[1])?;
            let refs: Vec<&[f64]> = g.iter().map(Vec::as_slice).collect();
            let n: usize = g.iter().map(Vec::len).sum();
            let got = stats::kruskal_wallis(&refs, &mut vec![0.0; 2 * n], &mut vec![0; n])?;
            let a = entry(table, "kruskal_wallis", "f64");
            let (h, tc, p) = (num(&r[2])?, num(&r[3])?, num(&r[4])?);
            // The test also accepts an exact zero statistic and an absolute 1e-14 on the p value.
            a.near(
                got.h,
                h,
                h.abs(),
                if got.h == 0.0 {
                    f64::INFINITY
                } else {
                    1e-11 * h.abs()
                },
                eps,
                &r[1],
            );
            a.near(
                got.tie_correction,
                tc,
                tc.abs(),
                1e-11 * tc.abs(),
                eps,
                &r[1],
            );
            a.near(
                got.p_value,
                p,
                p.abs().max(1.0),
                (1e-9 * p.abs()).max(1e-14),
                eps,
                &r[1],
            );
        }
        ljung_rows::<f64>(data, 1e-12, "f64", table)?;
        ljung_rows::<f32>(data, 2e-6, "f32", table)?;
        for r in tsv(&fixtures.join("categorical.tsv"))? {
            match r[0].as_str() {
                "phi" => {
                    let t = counts(&r[1])?;
                    let got = c::phi_coefficient::<f64>(t[0], t[1], t[2], t[3])?;
                    let w = num(&r[2])?;
                    entry(table, "phi_coefficient", "f64").rel(got, w, 1e-12, 1e-300, eps, &r[1]);
                }
                "mcnemar" => {
                    let a = counts(&r[1])?;
                    let got = c::mcnemar::<f64>(a[0], a[1], a[2] == 1)?;
                    let e = entry(table, "mcnemar", "f64");
                    e.rel(got.statistic, num(&r[2])?, 1e-12, 1e-300, eps, &r[1]);
                    let tol = if a[0] + a[1] > 1000 { 1e-10 } else { 1e-12 };
                    let w = num(&r[4])?;
                    e.near(got.p_value, w, w.abs(), tol * w.abs() + 1e-300, eps, &r[1]);
                }
                _ => {}
            }
        }
        for r in tsv(&fixtures.join("variance_tests.tsv"))? {
            if r[0] != "levene" {
                continue;
            }
            let centre = match r[1].as_str() {
                "mean" => Centre::Mean,
                "median" => Centre::Median,
                "trim:1/4" => Centre::Trimmed(0.25),
                "trim:1/10" => Centre::Trimmed(0.1),
                _ => return Err("centre".into()),
            };
            let g = groups64(&r[2])?;
            let refs: Vec<&[f64]> = g.iter().map(Vec::as_slice).collect();
            let mut work = vec![0.0; g.iter().map(Vec::len).sum()];
            let got = stats::levene(&refs, centre, &mut work)?;
            let a = entry(table, "levene", "f64");
            a.rel(
                got.statistic,
                num(&r[3])?,
                1e-11,
                f64::MIN_POSITIVE,
                eps,
                &r[2],
            );
            a.rel(got.df1, num(&r[4])?, 0.0, f64::MIN_POSITIVE, eps, &r[2]);
            a.rel(got.df2, num(&r[5])?, 0.0, f64::MIN_POSITIVE, eps, &r[2]);
            a.rel(got.p, num(&r[6])?, 1e-9, f64::MIN_POSITIVE, eps, &r[2]);
        }
        Ok(())
    }

    fn ljung_rows<T: Float>(data: &Path, rel: f64, kind: &str, table: &mut Table) -> Fallible<()> {
        let eps = T::EPSILON.to_f64();
        for r in tsv(&data.join("autocorr.tsv"))? {
            if r[0] != "ljung_box" {
                continue;
            }
            let lag: usize = r[2].strip_prefix("max_lag=").ok_or("lag")?.parse()?;
            let q = ricemath_descriptive_stats::autocorr::ljung_box(&list::<T>(&r[1])?, lag)?;
            entry(table, "ljung_box", kind).rel(q.to_f64(), num(&r[3])?, rel, 1.0, eps, &r[1]);
        }
        Ok(())
    }

    /// The functions that part 2 of the report added.
    const PART_TWO: &[&str] = &[
        "kruskal_wallis",
        "ljung_box",
        "mcnemar",
        "phi_coefficient",
        "kaplan_meier_interval",
        "kaplan_meier_mean",
        "logrank_test",
        "kendall_tau_b_merge",
        "pearson_test",
        "spearman_test",
        "kolmogorov_exact_sf",
        "kde_gaussian",
        "kde_gaussian_cdf",
        "weighted_variance_frequency",
        "weighted_variance_reliability",
        "p_adjust",
        "reject",
        "weighted_median",
        "weighted_quantile",
        "weighted_quantile_sorted",
        "linear_band",
        "linear_fit",
        "linear_fit_origin",
        "linear_fit_weighted",
        "multi_fit",
        "poly_fit",
        "theil_sen",
        "t_test_one_sample",
        "t_test_one_sample_from_summary",
        "t_test_paired",
        "t_test_two_sample",
        "t_test_two_sample_from_summary",
        "levene",
    ];

    /// Entries for the functions added after the first release. They follow the old entries,
    /// so no old line of the report moves.
    pub(super) fn extra(fixtures: &Path) -> Fallible<(Table, Table)> {
        let data = fixtures.parent().ok_or("tests folder")?.join("data");
        let mut table = Table::new();
        anova_rows(fixtures, &mut table)?;
        categorical_rows(fixtures, &mut table)?;
        variance_rows(fixtures, &mut table)?;
        t_rows(&data, &mut table)?;
        ad_rows(fixtures, &mut table)?;
        let rd = |name: &str| fs::read_to_string(data.join(name));
        correlation_rows::<f64>(&rd("correlation_tests.tsv")?, "f64", &mut table)?;
        correlation_rows::<f32>(&rd("correlation_tests_f32.tsv")?, "f32", &mut table)?;
        kendall_merge_rows::<f64>(&rd("kendall_merge.tsv")?, "f64", &mut table)?;
        kendall_merge_rows::<f32>(&rd("kendall_merge_f32.tsv")?, "f32", &mut table)?;
        regression_rows::<f64>(&rd("regression.tsv")?, "f64", &mut table)?;
        regression_rows::<f32>(&rd("regression.tsv")?, "f32", &mut table)?;
        p_adjust_rows(fixtures, &mut table)?;
        censored_more_rows(fixtures, &mut table)?;
        test_rows(fixtures, &data, &mut table)?;
        t_test_rows(&data, &mut table)?;
        weighted_rows::<f64>(
            &fs::read_to_string(data.join("weighted_quantile.tsv"))?,
            "f64",
            true,
            &mut table,
        )?;
        weighted_rows::<f32>(
            &fs::read_to_string(data.join("weighted_quantile_f32.tsv"))?,
            "f32",
            true,
            &mut table,
        )?;
        weighted_rows::<f64>(
            &fs::read_to_string(data.join("weighted_variance.tsv"))?,
            "f64",
            false,
            &mut table,
        )?;
        weighted_rows::<f32>(
            &fs::read_to_string(data.join("weighted_variance_f32.tsv"))?,
            "f32",
            false,
            &mut table,
        )?;
        censored_rows(fixtures, &mut table)?;
        autocorr_rows::<f64>(&data, 1e-12, "f64", &mut table)?;
        autocorr_rows::<f32>(&data, 2e-6, "f32", &mut table)?;
        histogram_rows::<f64>(&data, 1e-12, "f64", &mut table)?;
        histogram_rows::<f32>(&data, 2e-6, "f32", &mut table)?;
        let read = |name: &str| fs::read_to_string(data.join(name));
        hl_rows::<f64>(&read("hl_shift.tsv")?, "f64", &mut table)?;
        hl_rows::<f32>(&read("hl_shift_f32.tsv")?, "f32", &mut table)?;
        fisher_rows::<f64>(&read("odds_ratio.tsv")?, "f64", &mut table)?;
        fisher_rows::<f32>(&read("odds_ratio_f32.tsv")?, "f32", &mut table)?;
        // The entries of part 2 follow all the older ones, so no old line of the report moves.
        let mut later = Table::new();
        let keys: Vec<String> = table
            .keys()
            .filter(|k| PART_TWO.contains(&k.rsplit_once('.').map_or("", |(n, _)| n)))
            .cloned()
            .collect();
        for key in keys {
            if let Some(v) = table.remove(&key) {
                later.insert(key, v);
            }
        }
        Ok((table, later))
    }
}
use more::extra;

fn generate(root: &Path) -> Fallible<String> {
    let samples = samples(root)?;
    let mut report = BTreeMap::new();
    replay::<f64>(root, "values.tsv", &samples, &mut report, "f64")?;
    replay::<f32>(root, "values_f32.tsv", &samples, &mut report, "f32")?;
    assert_eq!(report.len(), 50, "25 functions and two types");
    let (added, later) = extra(root)?;
    let total = report.len() + added.len() + later.len();
    let mut json = String::from("{\n");
    for (i, (key, r)) in report
        .iter()
        .chain(added.iter())
        .chain(later.iter())
        .enumerate()
    {
        // Scientific notation with two fractional digits gives three significant digits.
        write!(
            json,
            "  \"{key}\": {{\"error_rows\": {}, \"errors_matched\": {}, \"max_error_eps_scale\": {:.2e}, \"route_x_rows\": {}, \"value_rows\": {}}}{}",
            r.error_rows,
            r.errors_matched,
            r.max_error,
            r.route_x_rows,
            r.value_rows,
            if i + 1 == total {
                "\n"
            } else if i % 2 == 1 {
                ",\n"
            } else {
                ", "
            }
        )?;
    }
    json.push_str("}\n");
    Ok(json)
}
fn main() -> Fallible<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = std::env::args_os()
        .nth(1)
        .map_or_else(|| root.join("docs/validation-report.json"), Into::into);
    fs::write(output, generate(&root.join("tests/fixtures"))?)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test]
    fn report_matches_committed_file_and_repeats() -> super::Fallible<()> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let report = super::generate(&root.join("tests/fixtures"))?;
        assert_eq!(report, super::generate(&root.join("tests/fixtures"))?);
        assert_eq!(
            report,
            std::fs::read_to_string(root.join("docs/validation-report.json"))?
        );
        Ok(())
    }
}
