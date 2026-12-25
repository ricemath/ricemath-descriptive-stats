//! Running histogram, quantile sketch and skip forms: oracle tests against exact quantiles.
use ricemath_descriptive_stats::streaming::{
    ExponentialMoments, QuantileSketch, RunningCovariance, RunningHistogram, RunningMoments,
    RunningWeighted,
};

const ALPHA: f64 = 0.01;
const PROBS: [f64; 4] = [0.01, 0.5, 0.95, 0.99];

struct Lcg(u64);
impl Lcg {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.unit(), self.unit());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

fn data(kind: &str, n: usize) -> Vec<f64> {
    let mut g = Lcg(12345);
    (0..n)
        .map(|i| match kind {
            "uniform" => 1.0 + 999.0 * g.unit(),
            "normal" => 50.0 * g.normal(),
            "long-tail" => (2.0 * g.normal()).exp(),
            "constant" => 7.25,
            _ => {
                if i % 2 == 0 {
                    100.0 + g.normal()
                } else {
                    -10_000.0 + 5.0 * g.normal()
                }
            }
        })
        .collect()
}

/// Exact quantile: the order statistic of rank `ceil(q n)`.
fn exact(sorted: &[f64], q: f64) -> f64 {
    let n = u32::try_from(sorted.len()).unwrap();
    let rank = (1..=n)
        .find(|&r| f64::from(r) >= q * f64::from(n))
        .unwrap_or(n);
    sorted[usize::try_from(rank).unwrap() - 1]
}

const KINDS: [&str; 5] = ["uniform", "normal", "long-tail", "constant", "two-group"];

fn sketch<'a>(pos: &'a mut [u64], neg: &'a mut [u64]) -> QuantileSketch<'a, f64> {
    QuantileSketch::new(ALPHA, 1e-3, pos, neg).unwrap()
}

#[test]
fn sketch_quantiles_within_stated_error() {
    for kind in KINDS {
        let xs = data(kind, 20_000);
        let (mut p, mut m) = (vec![0u64; 2000], vec![0u64; 2000]);
        let mut s = sketch(&mut p, &mut m);
        s.push_slice(&xs).unwrap();
        let mut sorted = xs.clone();
        sorted.sort_by(f64::total_cmp);
        for q in PROBS {
            let got = s.quantile(q).unwrap();
            let want = exact(&sorted, q);
            assert!(got.bound_holds, "{kind} {q}");
            assert!(
                (got.value - want).abs() <= s.relative_error() * want.abs() * (1.0 + 1e-9),
                "{kind} q={q}: {} vs {want}",
                got.value
            );
        }
    }
}

#[test]
fn sketch_merge_equals_one_pass_and_order_is_free() {
    for kind in KINDS {
        let xs = data(kind, 5000);
        let (mut p1, mut m1) = (vec![0u64; 2000], vec![0u64; 2000]);
        let (mut p2, mut m2) = (vec![0u64; 2000], vec![0u64; 2000]);
        let (mut p3, mut m3) = (vec![0u64; 2000], vec![0u64; 2000]);
        let (mut p4, mut m4) = (vec![0u64; 2000], vec![0u64; 2000]);
        let mut whole = sketch(&mut p1, &mut m1);
        whole.push_slice(&xs).unwrap();
        let mut a = sketch(&mut p2, &mut m2);
        let mut b = sketch(&mut p3, &mut m3);
        a.push_slice(&xs[..1777]).unwrap();
        b.push_slice(&xs[1777..]).unwrap();
        a.merge(&b).unwrap();
        let mut rev = sketch(&mut p4, &mut m4);
        let back: Vec<f64> = xs.iter().rev().copied().collect();
        rev.push_slice(&back).unwrap();
        assert_eq!(a.count(), whole.count());
        for i in 0..=100 {
            let q = f64::from(i) / 100.0;
            assert_eq!(a.quantile(q).unwrap(), whole.quantile(q).unwrap(), "{kind}");
            assert_eq!(
                rev.quantile(q).unwrap(),
                whole.quantile(q).unwrap(),
                "{kind}"
            );
        }
    }
}

#[test]
fn sketch_merge_rejects_different_memory() {
    let (mut p1, mut m1) = (vec![0u64; 10], vec![0u64; 10]);
    let (mut p2, mut m2) = (vec![0u64; 11], vec![0u64; 11]);
    let mut a = sketch(&mut p1, &mut m1);
    let b = sketch(&mut p2, &mut m2);
    assert!(a.merge(&b).is_err());
}

#[test]
fn sketch_marks_range_beyond_memory() {
    let xs = data("uniform", 5000);
    let (mut p, mut m) = (vec![0u64; 10], vec![0u64; 10]);
    let mut s = QuantileSketch::new(ALPHA, 1.0, &mut p, &mut m).unwrap();
    s.push_slice(&xs).unwrap();
    assert!(s.outside_count() > 0);
    assert!(!s.quantile(0.5).unwrap().bound_holds);
    assert!(!s.quantile(0.99).unwrap().bound_holds);
    let (lo, hi) = s.covered_range().unwrap();
    assert!(lo < hi);
    // Small values below the range: the lowest quantile is marked too, never silent.
    let (mut p, mut m) = (vec![0u64; 10], vec![0u64; 10]);
    let mut t = QuantileSketch::new(ALPHA, 1e6, &mut p, &mut m).unwrap();
    t.push_slice(&[-5.0, 0.0, 3.0]).unwrap();
    assert!(!t.quantile(0.0).unwrap().bound_holds);
    assert!(t.quantile(0.5).unwrap().bound_holds);
    assert!(!t.quantile(1.0).unwrap().bound_holds);
}

#[test]
fn sketch_argument_errors() {
    let (mut p, mut m) = (vec![0u64; 4], vec![0u64; 4]);
    assert!(QuantileSketch::new(0.0, 1.0, &mut p, &mut m).is_err());
    assert!(QuantileSketch::new(1.0, 1.0, &mut p, &mut m).is_err());
    assert!(QuantileSketch::new(0.01, 0.0, &mut p, &mut m).is_err());
    let mut s = QuantileSketch::new(0.01, 1.0, &mut p, &mut m).unwrap();
    assert!(s.quantile(0.5).is_err());
    assert!(s.push(f64::NAN).is_err());
    assert!(s.push_slice(&[1.0, f64::INFINITY]).is_err());
    assert_eq!(s.count(), 0);
    s.push(2.0).unwrap();
    assert!(s.quantile(1.5).is_err());
    s.reset();
    assert_eq!(s.count(), 0);
}

#[test]
fn skip_forms_count_the_skipped() {
    let xs = [1.0, f64::NAN, 2.0, f64::NAN, 3.0];
    let mut m = RunningMoments::<f64>::new();
    assert_eq!(m.push_slice_skipping(&xs).unwrap(), 2);
    assert_eq!(m.count(), 3);
    assert!((m.mean().unwrap() - 2.0).abs() < 1e-15);
    assert!(RunningMoments::<f64>::new().push_slice(&xs).is_err());
    let mut e = ExponentialMoments::<f64>::new(0.5).unwrap();
    assert_eq!(e.push_slice_skipping(&xs).unwrap(), 2);
    assert_eq!(e.count(), 3);
    let ys = [1.0, 2.0, f64::INFINITY, 4.0, 5.0];
    let mut c = RunningCovariance::<f64>::new();
    assert_eq!(c.push_slice_skipping(&xs, &ys).unwrap(), 3);
    assert_eq!(c.count(), 2);
    assert!(c.push_slice_skipping(&xs, &ys[..2]).is_err());
    let ws = [1.0; 5];
    let mut w = RunningWeighted::<f64>::new();
    assert_eq!(w.push_slice_skipping(&xs, &ws).unwrap(), 2);
    assert_eq!(w.count(), 3);
    let (mut p, mut n) = (vec![0u64; 4], vec![0u64; 4]);
    let mut s = QuantileSketch::new(0.01, 0.5, &mut p, &mut n).unwrap();
    assert_eq!(s.push_slice_skipping(&xs).unwrap(), 2);
    assert_eq!(s.count(), 3);
    let edges = [0.0, 2.0, 4.0];
    let mut counts = [0u64; 2];
    let mut h = RunningHistogram::new(&edges, &mut counts).unwrap();
    assert_eq!(h.push_slice_skipping(&xs).unwrap(), 2);
    assert_eq!(h.count(), 3);
}

#[test]
fn histogram_counts_merge_density_and_quantile_bins() {
    let xs = data("uniform", 10_000);
    let edges: Vec<f64> = (0..=10).map(|i| 100.0 * f64::from(i)).collect();
    let (mut c1, mut c2, mut c3) = ([0u64; 10], [0u64; 10], [0u64; 10]);
    let mut whole = RunningHistogram::new(&edges, &mut c1).unwrap();
    whole.push_slice(&xs).unwrap();
    let mut a = RunningHistogram::new(&edges, &mut c2).unwrap();
    let mut b = RunningHistogram::new(&edges, &mut c3).unwrap();
    a.push_slice(&xs[..3000]).unwrap();
    b.push_slice(&xs[3000..]).unwrap();
    a.merge(&b).unwrap();
    assert_eq!(a.counts(), whole.counts());
    assert_eq!((a.below(), a.above()), (whole.below(), whole.above()));
    assert_eq!(whole.below(), 0);
    assert_eq!(whole.above(), 0);
    assert_eq!(whole.count(), 10_000);
    let mut dens = [0.0; 10];
    whole.density(&mut dens).unwrap();
    let area: f64 = dens.iter().map(|d| d * 100.0).sum();
    assert!((area - 1.0).abs() < 1e-12);
    let mut sorted = xs.clone();
    sorted.sort_by(f64::total_cmp);
    for q in PROBS {
        let (lo, hi) = whole.quantile_bins(q).unwrap();
        let want = exact(&sorted, q);
        assert!(lo <= want && want <= hi, "{q}: {lo} {want} {hi}");
    }
}

#[test]
fn histogram_edges_outliers_and_errors() {
    let edges = [0.0, 1.0, 2.0];
    let mut counts = [0u64; 2];
    let mut h = RunningHistogram::new(&edges, &mut counts).unwrap();
    h.push_slice(&[-1.0, 0.0, 1.0, 2.0, 3.0, 3.5]).unwrap();
    assert_eq!(h.counts(), &[1, 2]);
    assert_eq!((h.below(), h.above()), (1, 2));
    assert!(h.quantile_bins(0.0).is_err());
    assert!(h.quantile_bins(1.0).is_err());
    assert_eq!(h.quantile_bins(0.5).unwrap(), (1.0, 2.0));
    assert!(h.quantile_bins(2.0).is_err());
    assert!(h.push_slice(&[1.0, f64::NAN]).is_err());
    assert_eq!(h.count(), 6);
    let mut small = [0.0; 1];
    assert!(h.density(&mut small).is_err());
    let other_edges = [0.0, 1.0, 3.0];
    let mut oc = [0u64; 2];
    let o = RunningHistogram::new(&other_edges, &mut oc).unwrap();
    assert!(h.merge(&o).is_err());
    let mut bad = [0u64; 2];
    assert!(RunningHistogram::new(&[0.0, 0.0, 1.0], &mut bad).is_err());
    assert!(RunningHistogram::new(&[0.0, 1.0], &mut bad).is_err());
    h.reset();
    assert_eq!(h.count(), 0);
}

#[test]
fn chunk_loop_stays_in_fixed_memory() {
    // The loop of docs/pages/functions.md: one chunk at a time, one sketch.
    let xs = data("normal", 30_000);
    let (mut p, mut m) = (vec![0u64; 2000], vec![0u64; 2000]);
    let mut s = sketch(&mut p, &mut m);
    for chunk in xs.chunks(1024) {
        assert_eq!(s.push_slice_skipping(chunk).unwrap(), 0);
    }
    assert_eq!(s.count(), 30_000);
}

#[test]
fn page_examples_print_their_results() {
    let (mut p, mut n) = ([0u64; 100], [0u64; 100]);
    let mut s = QuantileSketch::<f64>::new(0.01, 1.0, &mut p, &mut n).unwrap();
    s.push_slice(&[1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    let m = s.quantile(0.5).unwrap();
    assert_eq!(format!("{:.1} {}", m.value, m.bound_holds), "3.0 true");
    let edges = [0.0, 10.0, 20.0];
    let mut counts = [0u64; 2];
    let mut h = RunningHistogram::new(&edges, &mut counts).unwrap();
    h.push_slice(&[1.0, 5.0, 12.0, 30.0]).unwrap();
    assert_eq!(
        format!("{:?} {} {}", h.counts(), h.above(), h.count()),
        "[2, 1] 1 4"
    );
    let (mut p, mut n) = ([0u64; 2000], [0u64; 2000]);
    let mut s = QuantileSketch::<f64>::new(0.01, 1e-3, &mut p, &mut n).unwrap();
    let mut chunk = [0.0f64; 4];
    for start in 0..3u32 {
        for (slot, k) in chunk.iter_mut().zip(1..) {
            *slot = f64::from(start * 4 + k);
        }
        assert_eq!(s.push_slice_skipping(&chunk).unwrap(), 0);
    }
    let m = s.quantile(0.5).unwrap();
    assert_eq!(format!("{:.1} {}", m.value, m.bound_holds), "5.9 true");
}
