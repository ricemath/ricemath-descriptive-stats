//! A treated and a control group: the ratio of the means with honest limits.
use core::error::Error as StdError;
use ricemath_descriptive_stats::{
    RatioKind, Variances, ratio_of_means, ratio_of_means_from_summary, ratio_of_means_paired,
};
use std::io::Write as _;

fn shape(out: &mut impl std::io::Write, kind: RatioKind<f64>) -> std::io::Result<()> {
    match kind {
        RatioKind::Bounded { lower, upper } => writeln!(out, "  between {lower:.4} and {upper:.4}"),
        RatioKind::Outside { up_to, from } => {
            writeln!(out, "  at most {up_to:.4} or at least {from:.4}")
        }
        RatioKind::AtMost(v) => writeln!(out, "  at most {v:.4}"),
        RatioKind::AtLeast(v) => writeln!(out, "  at least {v:.4}"),
        _ => writeln!(out, "  any ratio fits the data"),
    }
}

fn main() -> Result<(), Box<dyn StdError>> {
    let mut out = std::io::stdout();
    let treated = [12.1_f64, 13.4, 11.8, 12.9, 13.1, 12.5];
    for (label, control) in [
        ("clear control", [6.1_f64, 5.8, 6.4, 6.0, 5.7, 6.2]),
        ("noisy control", [1.4_f64, -0.9, 1.1, -0.6, 1.7, -0.5]),
    ] {
        let r = ratio_of_means(&treated, &control, Variances::Pooled, 0.95)?;
        writeln!(out, "{label}: ratio = {:.4}, df = {:.1}", r.ratio, r.df)?;
        shape(&mut out, r.kind)?;
    }
    let r = ratio_of_means_from_summary(12.5_f64, 0.7, 5, 6.0, 0.3, 5, Variances::Welch, 0.95)?;
    writeln!(out, "summary: ratio = {:.4}, df = {:.2}", r.ratio, r.df)?;
    shape(&mut out, r.kind)?;
    let before = [10.0_f64, 12.0, 9.5, 11.0, 10.5, 12.5];
    let after = [5.2_f64, 6.1, 4.6, 5.8, 5.1, 6.4];
    let r = ratio_of_means_paired(&before, &after, 0.95)?;
    writeln!(out, "paired: ratio = {:.4}", r.ratio)?;
    shape(&mut out, r.kind)?;
    Ok(())
}
