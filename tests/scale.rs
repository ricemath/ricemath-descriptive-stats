//! Replay and property checks for robust scale estimators.
mod common;
use common::Out;
use ricemath_stats::scale::{mad, mad_normal, qn, sn};
use ricemath_stats::{Error, MAD_NORMAL};

#[test]
fn mad_f64_replay() {
    assert_eq!(common::replay::<f64, _>("mad", |x, _, _| {
        mad(&mut x.to_vec(), &mut vec![0.0; x.len()]).map(Out::Value)
    }), (17, 3));
}

#[test]
fn mad_f32_replay() {
    assert_eq!(common::replay::<f32, _>("mad", |x, _, _| {
        mad(&mut x.to_vec(), &mut vec![0.0; x.len()]).map(Out::Value)
    }), (17, 5));
}

#[test]
fn mad_normal_f64_replay() {
    assert_eq!(common::replay::<f64, _>("mad_normal", |x, _, _| {
        mad_normal(&mut x.to_vec(), &mut vec![0.0; x.len()]).map(Out::Value)
    }), (17, 3));
}

#[test]
fn mad_normal_f32_replay() {
    assert_eq!(common::replay::<f32, _>("mad_normal", |x, _, _| {
        mad_normal(&mut x.to_vec(), &mut vec![0.0; x.len()]).map(Out::Value)
    }), (17, 5));
}

#[test]
fn sn_f64_replay() {
    assert_eq!(common::replay::<f64, _>("sn", |x, _, _| {
        sn(x, &mut vec![0.0; 2 * x.len()]).map(Out::Value)
    }), (17, 4));
}

#[test]
fn sn_f32_replay() {
    assert_eq!(common::replay::<f32, _>("sn", |x, _, _| {
        sn(x, &mut vec![0.0; 2 * x.len()]).map(Out::Value)
    }), (17, 6));
}

#[test]
fn qn_f64_replay() {
    assert_eq!(common::replay::<f64, _>("qn", |x, _, _| {
        qn(x, &mut vec![0.0; x.len() * x.len().saturating_sub(1) / 2]).map(Out::Value)
    }), (17, 5));
}

#[test]
fn qn_f32_replay() {
    assert_eq!(common::replay::<f32, _>("qn", |x, _, _| {
        qn(x, &mut vec![0.0; x.len() * x.len().saturating_sub(1) / 2]).map(Out::Value)
    }), (17, 6));
}

