//! Given worked samples, when the wasm numbers 108 to 110 run, then every value has the bits of the Rust result,
//! an absent shape value is NaN and a bad input gives an error that names its argument.
#![cfg(test)]
use ricemath_descriptive_stats::whole_task as w;
use ricemath_descriptive_stats_wasm::{Fault, call};

const A: [f64; 8] = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
const X: [f64; 5] = [5.1, 4.9, 5.6, 5.8, 6.0];
const Y: [f64; 6] = [4.2, 4.4, 4.8, 4.1, 4.6, 4.5];

fn n(v: &[f64]) -> f64 {
    f64::from(u32::try_from(v.len()).expect("small"))
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|b| b.to_bits()).collect()
}

fn field(e: Fault) -> String {
    match e {
        Fault::Core(f) => {
            let d = f.detail();
            let b: Vec<u8> = d
                .field
                .iter()
                .take_while(|v| **v != 0)
                .map(|v| v.to_ne_bytes()[0])
                .collect();
            String::from_utf8(b).expect("text")
        }
        Fault::BadCall(r) => r.to_owned(),
    }
}

#[test]
fn describe_has_the_bits_of_rust() {
    let mut out = Vec::new();
    call::<f64>(108, &[&[n(&A)], &A[..], &[0.95]].concat(), &mut out).unwrap();
    let r = w::describe_sample(&A, 0.95, &mut [0.0; 8]).unwrap();
    let want = [
        8.0,
        r.mean,
        r.variance,
        r.std_dev,
        r.std_error,
        r.mean_low,
        r.mean_high,
        r.smallest,
        r.q1,
        r.median,
        r.q3,
        r.largest,
        r.iqr,
        r.skewness.unwrap(),
        r.kurtosis.unwrap(),
    ];
    assert_eq!(bits(&out), bits(&want));
    let mut out = Vec::new();
    call::<f64>(108, &[2.0, 1.0, 2.0, 0.95], &mut out).unwrap();
    assert_eq!(out.len(), 15);
    assert_eq!(
        out[13].is_nan(),
        w::describe_sample(&[1.0, 2.0], 0.95, &mut [0.0; 2])
            .unwrap()
            .skewness
            .is_none()
    );
}

#[test]
fn groups_and_pairs_have_the_bits_of_rust() {
    let mut out = Vec::new();
    call::<f64>(
        109,
        &[&[n(&X)], &X[..], &[n(&Y)], &Y[..], &[0.95]].concat(),
        &mut out,
    )
    .unwrap();
    let r = w::compare_two_groups(&X, &Y, 0.95).unwrap();
    let want = [
        5.0,
        6.0,
        r.mean_x,
        r.mean_y,
        r.difference,
        r.t,
        r.df,
        r.p_two_sided,
        r.difference_low,
        r.difference_high,
        r.cohen_d,
        r.hedges_g,
        r.g_low,
        r.g_high,
    ];
    assert_eq!(bits(&out), bits(&want));
    let (b, f) = (&X[..], &Y[..5]);
    call::<f64>(110, &[&[n(b)], b, &[n(f)], f, &[0.9]].concat(), &mut out).unwrap();
    let r = w::compare_paired(b, f, 0.9).unwrap();
    let want = [
        5.0,
        r.mean_difference,
        r.sd_difference,
        r.t,
        r.df,
        r.p_two_sided,
        r.difference_low,
        r.difference_high,
        r.effect_dz,
        r.dz_low,
        r.dz_high,
    ];
    assert_eq!(bits(&out), bits(&want));
}

#[test]
fn bad_input_names_the_argument() {
    let mut out = vec![99.0];
    let e = call::<f64>(108, &[&[n(&A)], &A[..], &[1.5]].concat(), &mut out).unwrap_err();
    assert_eq!(field(e), "confidence");
    let e = call::<f64>(108, &[2.0, 1.0, f64::INFINITY, 0.95], &mut out).unwrap_err();
    assert_eq!(field(e), "data");
    let e = call::<f64>(
        109,
        &[&[n(&X)], &X[..], &[2.0, f64::NAN, 1.0], &[0.95]].concat(),
        &mut out,
    )
    .unwrap_err();
    assert_eq!(field(e), "y");
    let e = call::<f64>(
        110,
        &[&[n(&X)], &X[..], &[2.0, 1.0, 2.0], &[0.95]].concat(),
        &mut out,
    )
    .unwrap_err();
    assert_eq!(field(e), "after");
    assert!(call::<f64>(110, &[], &mut out).is_err());
    assert_eq!(out, Vec::<f64>::new());
}
