//! Replay the generated fixtures and write a deterministic JSON agreement report.
//! An optional output path replaces the default `docs/validation-report.json`.
use core::error::Error as StdError;
use core::fmt::Write as _;
use ricemath_stats::{
    Alternative, Bias, Error, Float, Method, QuantileType, TieMethod, ZeroMethod,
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

fn alternative<T: Float>(v: T) -> Fallible<Alternative> {
    Ok(match integer::<_, u32>(v)? {
        0 => Alternative::TwoSided,
        1 => Alternative::Less,
        2 => Alternative::Greater,
        _ => return Err("bad alternative".into()),
    })
}

fn method<T: Float>(v: T) -> Fallible<Method> {
    Ok(match integer::<_, u32>(v)? {
        0 => Method::Exact,
        1 => Method::Asymptotic,
        _ => return Err("bad method".into()),
    })
}

fn call_test<T: Float>(
    name: &str,
    x: &[T],
    y: &[T],
    a: [T; 5],
    scratch: &mut [T],
) -> Fallible<Result<Vec<T>, Error>> {
    use ricemath_stats as stats;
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
            let zero = match integer::<_, u32>(a[0])? {
                0 => ZeroMethod::Wilcox,
                1 => ZeroMethod::Pratt,
                2 => ZeroMethod::Zsplit,
                _ => return Err("bad zero method".into()),
            };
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
    use ricemath_stats as stats;
    let n = x.len();
    let mut scratch = vec![
        T::ZERO;
        (n * (n + 1) / 2 + 1)
            .max(n + y.len())
            .max(n * y.len() / 2 + 1)
            .max(3 * n)
    ];
    let bias = || -> Fallible<Bias> {
        Ok(match integer::<_, u32>(a[0])? {
            0 => Bias::Biased,
            1 => Bias::Corrected,
            _ => return Err("bad bias".into()),
        })
    };
    let kind = |v| -> Fallible<QuantileType> {
        QuantileType::from_number(integer(v)?).ok_or_else(|| "bad quantile type".into())
    };
    let result = match name {
        "sort_values" => return Ok(stats::sort_values(x).map(|()| x.to_vec())),
        "rank" => {
            let tie = match integer::<_, u32>(a[0])? {
                0 => TieMethod::Average,
                1 => TieMethod::Min,
                2 => TieMethod::Max,
                3 => TieMethod::Dense,
                4 => TieMethod::Ordinal,
                _ => return Err("bad tie method".into()),
            };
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
        a1,
        a2,
        a3,
        a4,
        a5,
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
    for (slot, text) in args.iter_mut().zip([a1, a2, a3, a4, a5]) {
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

fn generate(root: &Path) -> Fallible<String> {
    let samples = samples(root)?;
    let mut report = BTreeMap::new();
    replay::<f64>(root, "values.tsv", &samples, &mut report, "f64")?;
    replay::<f32>(root, "values_f32.tsv", &samples, &mut report, "f32")?;
    assert_eq!(report.len(), 50, "25 functions and two types");
    let mut json = String::from("{\n");
    for (i, (key, r)) in report.iter().enumerate() {
        // Scientific notation with two fractional digits gives three significant digits.
        writeln!(
            json,
            "  \"{key}\": {{\"error_rows\": {}, \"errors_matched\": {}, \"max_error_eps_scale\": {:.2e}, \"route_x_rows\": {}, \"value_rows\": {}}}{}",
            r.error_rows,
            r.errors_matched,
            r.max_error,
            r.route_x_rows,
            r.value_rows,
            if i + 1 == report.len() {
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
