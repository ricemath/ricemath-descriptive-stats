//! Histograms, bin-width rules and kernel density: oracle replay (f64 and f32), documented edge
//! cases and one invalid input for each limited argument.
use ricemath_descriptive_stats::histogram::{
    bandwidth_scott, bandwidth_silverman, bin_width_freedman_diaconis, bin_width_scott,
    bin_width_sturges, histogram_counts, histogram_density, histogram_equal_counts,
    histogram_equal_density, histogram_weighted, histogram_weighted_density, kde_gaussian,
    kde_gaussian_cdf,
};
use ricemath_descriptive_stats::{Error, Float};

struct Row {
    data: String,
    aux: Vec<(String, String)>,
    expected: Vec<f64>,
}

fn nums<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .filter(|v| !v.is_empty() && *v != "-")
        .map(|v| T::from_f64(v.parse().unwrap_or(f64::NAN)))
        .collect()
}

fn rows(name: &str) -> Vec<Row> {
    let text = std::fs::read_to_string("tests/data/histogram.tsv").expect("data file");
    text.lines()
        .filter(|l| !l.starts_with('#') && l.split('\t').next() == Some(name))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Row {
                data: f[1].to_string(),
                aux: f[2]
                    .split(';')
                    .filter_map(|kv| kv.split_once('='))
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                expected: f[3]
                    .split(',')
                    .map(|v| v.parse().expect("number"))
                    .collect(),
            }
        })
        .collect()
}

impl Row {
    fn list<T: Float>(&self, key: &str) -> Vec<T> {
        let v = self.aux.iter().find(|(k, _)| k == key).expect("key");
        nums(&v.1)
    }
    fn bins(&self) -> usize {
        let v = self.aux.iter().find(|(k, _)| k == "bins").expect("bins");
        v.1.parse().expect("bins")
    }
    fn one<T: Float>(&self, key: &str) -> T {
        self.list::<T>(key)[0]
    }
}

fn close(got: &[f64], want: &[f64], rel: f64, what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g - w).abs() <= rel * w.abs().max(1.0),
            "{what}: {g} vs {w}"
        );
    }
}

fn cnt(v: usize) -> f64 {
    f64::from(u32::try_from(v).expect("small"))
}

fn to64<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}

fn replay<T: Float>(rel: f64) {
    assert_eq!(replay_bins::<T>(rel), 140, "every data row was replayed");
}

fn replay_bins<T: Float>(rel: f64) -> usize {
    let mut total = 0;
    for r in rows("histogram_counts") {
        let (d, e) = (nums::<T>(&r.data), r.list::<T>("edges"));
        let mut counts = vec![0_usize; e.len() - 1];
        let inside = histogram_counts(&d, &e, &mut counts).unwrap();
        let mut got: Vec<f64> = counts.iter().map(|&c| cnt(c)).collect();
        got.push(cnt(inside));
        assert_eq!(got, r.expected, "counts are exact");
        total += 1;
    }
    for r in rows("histogram_density") {
        let (d, e) = (nums::<T>(&r.data), r.list::<T>("edges"));
        let (mut c, mut out) = (vec![0_usize; e.len() - 1], vec![T::ZERO; e.len() - 1]);
        histogram_density(&d, &e, &mut c, &mut out).unwrap();
        close(&to64(&out), &r.expected, rel, "density");
        total += 1;
    }
    for r in rows("histogram_equal_counts") {
        let d = nums::<T>(&r.data);
        let bins = r.bins();
        let mut c = vec![0_usize; bins];
        let inside = histogram_equal_counts(&d, r.one("lo"), r.one("hi"), bins, &mut c).unwrap();
        let mut got: Vec<f64> = c.iter().map(|&x| cnt(x)).collect();
        got.push(cnt(inside));
        assert_eq!(got, r.expected, "equal counts are exact");
        total += 1;
    }
    for r in rows("histogram_equal_density") {
        let d = nums::<T>(&r.data);
        let bins = r.bins();
        let (mut c, mut out) = (vec![0_usize; bins], vec![T::ZERO; bins]);
        histogram_equal_density(&d, r.one("lo"), r.one("hi"), bins, &mut c, &mut out).unwrap();
        close(&to64(&out), &r.expected, rel, "equal density");
        let width = (r.one::<f64>("hi") - r.one::<f64>("lo")) / cnt(bins);
        let integral: f64 = out.iter().map(|x| x.to_f64() * width).sum();
        assert!((integral - 1.0).abs() <= 10.0 * rel, "integral {integral}");
        total += 1;
    }
    for r in rows("histogram_weighted") {
        let (d, e) = (nums::<T>(&r.data), r.list::<T>("edges"));
        let mut sums = vec![T::ZERO; e.len() - 1];
        let t = histogram_weighted(&d, &r.list::<T>("weights"), &e, &mut sums).unwrap();
        let mut got = to64(&sums);
        got.push(t.to_f64());
        close(&got, &r.expected, rel, "weighted");
        total += 1;
    }
    for r in rows("histogram_weighted_density") {
        let (d, e) = (nums::<T>(&r.data), r.list::<T>("edges"));
        let mut out = vec![T::ZERO; e.len() - 1];
        histogram_weighted_density(&d, &r.list::<T>("weights"), &e, &mut out).unwrap();
        close(&to64(&out), &r.expected, rel, "weighted density");
        total += 1;
    }
    total + replay_rules::<T>(rel)
}

fn replay_rules<T: Float>(rel: f64) -> usize {
    let mut total = 0;
    for r in rows("bin_width_sturges") {
        let got = bin_width_sturges(&nums::<T>(&r.data)).unwrap().to_f64();
        close(&[got], &r.expected, rel, "sturges");
        total += 1;
    }
    for r in rows("bin_width_scott") {
        let got = bin_width_scott(&nums::<T>(&r.data)).unwrap().to_f64();
        close(&[got], &r.expected, rel, "scott width");
        total += 1;
    }
    for r in rows("bin_width_freedman_diaconis") {
        let got = bin_width_freedman_diaconis(&mut nums::<T>(&r.data))
            .unwrap()
            .to_f64();
        close(&[got], &r.expected, rel, "fd width");
        total += 1;
    }
    for r in rows("bandwidth_scott") {
        let got = bandwidth_scott(&nums::<T>(&r.data)).unwrap().to_f64();
        close(&[got], &r.expected, rel, "scott bandwidth");
        total += 1;
    }
    for r in rows("bandwidth_silverman") {
        let got = bandwidth_silverman(&nums::<T>(&r.data)).unwrap().to_f64();
        close(&[got], &r.expected, rel, "silverman bandwidth");
        total += 1;
    }
    for r in rows("kde_gaussian") {
        let got = kde_gaussian(&nums::<T>(&r.data), r.one("bandwidth"), r.one("at")).unwrap();
        close(&[got.to_f64()], &r.expected, rel, "kde");
        total += 1;
    }
    for r in rows("kde_gaussian_cdf") {
        let got = kde_gaussian_cdf(&nums::<T>(&r.data), r.one("bandwidth"), r.one("at")).unwrap();
        close(&[got.to_f64()], &r.expected, rel, "kde cdf");
        total += 1;
    }
    total
}

#[test]
fn oracle_replay_f64() {
    replay::<f64>(1e-12);
}

#[test]
fn oracle_replay_f32() {
    replay::<f32>(2e-6);
}

fn invalid(e: Result<impl core::fmt::Debug, Error>, arg: &str) {
    match e {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, arg),
        other => panic!("expected InvalidInput {arg}, got {other:?}"),
    }
}

#[test]
fn edge_values_belong_to_the_bin_on_the_right_and_the_last_edge_to_the_last_bin() {
    let mut c = [0_usize; 2];
    let inside = histogram_counts(&[0.0_f64, 1.0, 2.0, 2.5, -0.5], &[0.0, 1.0, 2.0], &mut c);
    assert_eq!((inside, c), (Ok(3), [1, 2]));
}

#[test]
fn documented_special_inputs() {
    let mut c = [0_usize; 1];
    let mut d = [0.0_f64; 1];
    // Nothing inside: counts are 0, a density has no value.
    assert_eq!(histogram_counts(&[9.0_f64], &[0.0, 1.0], &mut c), Ok(0));
    assert!(matches!(
        histogram_density(&[9.0_f64], &[0.0, 1.0], &mut c, &mut d),
        Err(Error::NoValue { .. })
    ));
    // Constant data: widths and bandwidths have no value; a density is a single spike.
    assert!(matches!(
        bin_width_sturges(&[2.0_f64; 5]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        bin_width_scott(&[2.0_f64; 5]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        bandwidth_scott(&[2.0_f64; 5]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        bandwidth_silverman(&[2.0_f64; 5]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        bin_width_freedman_diaconis(&mut [2.0_f64; 5]),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(
        kde_gaussian(&[2.0_f64; 3], 1.0, 2.0).unwrap(),
        0.398_942_280_401_432_7
    );
    // Far tail underflows to 0, not an error.
    assert_eq!(kde_gaussian(&[0.0_f64], 1.0, 1e3), Ok(0.0));
    // Weight zero adds nothing; all-zero weight inside has no density.
    let mut s = [0.0_f64; 1];
    assert_eq!(
        histogram_weighted(&[0.5_f64], &[0.0], &[0.0, 1.0], &mut s),
        Ok(0.0)
    );
    assert!(matches!(
        histogram_weighted_density(&[0.5_f64], &[0.0], &[0.0, 1.0], &mut d),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn kde_cdf_is_the_integral_of_the_density() {
    let data = [0.0_f64, 1.0, 1.5, 4.0];
    let h = 0.75;
    let (lo, hi, steps) = (-6.0_f64, 3.0, 9000_u32);
    let dx = (hi - lo) / f64::from(steps);
    let mut area = 0.0;
    for i in 0..steps {
        let a = kde_gaussian(&data, h, lo + (f64::from(i) + 0.5) * dx).unwrap();
        area += a * dx;
    }
    let cdf = kde_gaussian_cdf(&data, h, hi).unwrap() - kde_gaussian_cdf(&data, h, lo).unwrap();
    assert!((area - cdf).abs() < 1e-8, "{area} {cdf}");
}

#[test]
fn one_invalid_input_for_each_limited_argument() {
    let (mut c, mut d, mut s) = ([0_usize; 2], [0.0_f64; 2], [0.0_f64; 2]);
    let e = [0.0_f64, 1.0, 2.0];
    invalid(histogram_counts(&[], &e, &mut c), "data");
    invalid(histogram_counts(&[f64::NAN], &e, &mut c), "data");
    invalid(histogram_counts(&[1.0], &[0.0], &mut c), "edges");
    invalid(histogram_counts(&[1.0], &[0.0, 0.0, 1.0], &mut c), "edges");
    invalid(
        histogram_counts(&[1.0], &[0.0, f64::INFINITY], &mut c),
        "edges",
    );
    invalid(histogram_counts(&[1.0], &e, &mut [0_usize; 1]), "counts");
    invalid(
        histogram_density(&[1.0], &e, &mut c, &mut [0.0; 1]),
        "density",
    );
    invalid(
        histogram_equal_counts(&[1.0], f64::NAN, 1.0, 2, &mut c),
        "lo",
    );
    invalid(histogram_equal_counts(&[1.0], 1.0, 1.0, 2, &mut c), "hi");
    invalid(histogram_equal_counts(&[1.0], 0.0, 1.0, 0, &mut c), "bins");
    invalid(
        histogram_equal_counts(&[1.0], 0.0, 1.0, 3, &mut c),
        "counts",
    );
    invalid(
        histogram_equal_density(&[1.0], 0.0, 1.0, 2, &mut c, &mut [0.0; 1]),
        "density",
    );
    invalid(
        histogram_weighted(&[1.0], &[1.0, 2.0], &e, &mut s),
        "weights",
    );
    invalid(histogram_weighted(&[1.0], &[-1.0], &e, &mut s), "weights");
    invalid(
        histogram_weighted(&[1.0], &[f64::NAN], &e, &mut s),
        "weights",
    );
    invalid(
        histogram_weighted(&[1.0], &[1.0], &e, &mut [0.0; 1]),
        "sums",
    );
    invalid(
        histogram_weighted_density(&[1.0], &[1.0], &e, &mut [0.0; 1]),
        "density",
    );
    invalid(bin_width_sturges::<f64>(&[]), "data");
    invalid(bin_width_scott(&[1.0_f64]), "data");
    invalid(bin_width_freedman_diaconis(&mut [1.0_f64]), "data");
    invalid(bandwidth_scott(&[1.0_f64, f64::NAN]), "data");
    invalid(bandwidth_silverman(&[1.0_f64]), "data");
    invalid(kde_gaussian(&[], 1.0_f64, 0.0), "data");
    invalid(kde_gaussian(&[1.0], 0.0_f64, 0.0), "bandwidth");
    invalid(kde_gaussian(&[1.0], f64::NAN, 0.0), "bandwidth");
    invalid(kde_gaussian(&[1.0], 1.0_f64, f64::INFINITY), "at");
    invalid(kde_gaussian_cdf(&[1.0], -1.0_f64, 0.0), "bandwidth");
    invalid(kde_gaussian_cdf(&[1.0], 1.0_f64, f64::NAN), "at");
    invalid(kde_gaussian_cdf(&[f64::NAN], 1.0_f64, 0.0), "data");
    let _ = &mut d;
}
