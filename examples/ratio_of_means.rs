//! A treated and a control group: the ratio of the means with honest limits.
use ricemath_descriptive_stats::{RatioKind, Variances, ratio_of_means};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let treated = [12.1_f64, 13.4, 11.8, 12.9, 13.1, 12.5];
    for (label, control) in [
        ("clear control", [6.1_f64, 5.8, 6.4, 6.0, 5.7, 6.2]),
        ("noisy control", [1.4_f64, -0.9, 1.1, -0.6, 1.7, -0.5]),
    ] {
        let r = ratio_of_means(&treated, &control, Variances::Pooled, 0.95)?;
        println!("{label}: ratio = {:.4}, df = {:.1}", r.ratio, r.df);
        match r.kind {
            RatioKind::Bounded { lower, upper } => println!("  between {lower:.4} and {upper:.4}"),
            RatioKind::Outside { up_to, from } => {
                println!("  at most {up_to:.4} or at least {from:.4}");
            }
            RatioKind::AtMost(v) => println!("  at most {v:.4}"),
            RatioKind::AtLeast(v) => println!("  at least {v:.4}"),
            _ => println!("  any ratio fits the data"),
        }
    }
    Ok(())
}
