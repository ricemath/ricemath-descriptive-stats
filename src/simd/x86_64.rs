//! AVX2 kernels: one row in each lane (4 lanes of `f64`, 8 of `f32`). Every lane does the
//! operations of the scalar code in the same order. No fused multiply-add is used. A group
//! that is short, not finite, or has an odd result runs the scalar function lane by lane.

use core::arch::x86_64::{
    __m256, __m256d, _CMP_GE_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_andnot_pd, _mm256_andnot_ps,
    _mm256_blendv_pd, _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps,
    _mm256_storeu_pd, _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

use crate::error::Error;
use crate::float::Float;
use crate::support::count_of;
use crate::{correlation, moments};

macro_rules! avx2_kernels {
    ($t:ident, $v:ty, $n:literal, $add:ident, $sub:ident, $mul:ident, $div:ident,
     $set1:ident, $load:ident, $store:ident, $andnot:ident, $cmp:ident, $blend:ident) => {
        use super::*;

        #[target_feature(enable = "avx2")]
        fn load(a: [$t; $n]) -> $v {
            // SAFETY: `a` holds `$n` values, the width of the vector; the load is unaligned.
            unsafe { $load(a.as_ptr()) }
        }

        #[target_feature(enable = "avx2")]
        fn store(v: $v) -> [$t; $n] {
            let mut a = [0.0; $n];
            // SAFETY: `a` has room for `$n` values, the width of the vector; the store is unaligned.
            unsafe { $store(a.as_mut_ptr(), v) };
            a
        }

        /// Value `j` of each of the `$n` rows.
        #[target_feature(enable = "avx2")]
        fn column(data: &[$t], row_len: usize, j: usize) -> $v {
            load(core::array::from_fn(|i| {
                data.get(i * row_len + j).copied().unwrap_or(0.0)
            }))
        }

        /// The compensated (Neumaier) sum of `crate::support::Sum`, in each lane.
        #[derive(Clone, Copy)]
        struct Acc {
            s: $v,
            c: $v,
        }

        impl Acc {
            #[target_feature(enable = "avx2")]
            fn new() -> Self {
                let z = $set1(0.0);
                Self { s: z, c: z }
            }

            #[target_feature(enable = "avx2")]
            fn add(&mut self, x: $v) {
                let t = $add(self.s, x);
                let sign = $set1(-0.0);
                let ge = $cmp::<_CMP_GE_OQ>($andnot(sign, self.s), $andnot(sign, x));
                let big = $add(self.c, $add($sub(self.s, t), x));
                let small = $add(self.c, $add($sub(x, t), self.s));
                self.c = $blend(small, big, ge);
                self.s = t;
            }

            #[target_feature(enable = "avx2")]
            fn value(self) -> $v {
                $add(self.s, self.c)
            }
        }

        /// The corrected two-pass mean of each row.
        #[target_feature(enable = "avx2")]
        fn center(data: &[$t], row_len: usize, n: $v) -> $v {
            let mut sum = Acc::new();
            for j in 0..row_len {
                sum.add(column(data, row_len, j));
            }
            let m0 = $div(sum.value(), n);
            let mut fix = Acc::new();
            for j in 0..row_len {
                fix.add($sub(column(data, row_len, j), m0));
            }
            $add(m0, $div(fix.value(), n))
        }

        #[target_feature(enable = "avx2")]
        fn mean_group(data: &[$t], row_len: usize, n: $t) -> [$t; $n] {
            store(center(data, row_len, $set1(n)))
        }

        #[target_feature(enable = "avx2")]
        fn weight_totals(w: &[$t], row_len: usize) -> [$t; $n] {
            let mut sum = Acc::new();
            for j in 0..row_len {
                sum.add(column(w, row_len, j));
            }
            store(sum.value())
        }

        #[target_feature(enable = "avx2")]
        fn weighted_group(d: &[$t], w: &[$t], row_len: usize, total: [$t; $n]) -> [$t; $n] {
            let total = load(total);
            let mut sum = Acc::new();
            for j in 0..row_len {
                sum.add($mul(column(w, row_len, j), column(d, row_len, j)));
            }
            let m0 = $div(sum.value(), total);
            let mut fix = Acc::new();
            for j in 0..row_len {
                let dev = $sub(column(d, row_len, j), m0);
                fix.add($mul(column(w, row_len, j), dev));
            }
            store($add(m0, $div(fix.value(), total)))
        }

        #[target_feature(enable = "avx2")]
        fn pearson_group(x: &[$t], y: &[$t], row_len: usize, n: $t) -> [[$t; $n]; 3] {
            let n = $set1(n);
            let (mx, my) = (center(x, row_len, n), center(y, row_len, n));
            let (mut cross, mut xx, mut yy) = (Acc::new(), Acc::new(), Acc::new());
            for j in 0..row_len {
                let dx = $sub(column(x, row_len, j), mx);
                let dy = $sub(column(y, row_len, j), my);
                cross.add($mul(dx, dy));
                xx.add($mul(dx, dx));
                yy.add($mul(dy, dy));
            }
            [store(cross.value()), store(xx.value()), store(yy.value())]
        }

        /// The result of Pearson's r from the three sums, or NaN when the scalar function
        /// must decide (zero variance, a result outside [-1, 1]).
        fn pearson_value(sxy: $t, sxx: $t, syy: $t) -> $t {
            if !(sxx > 0.0 && syy > 0.0) {
                return $t::NAN;
            }
            let den = if sxx.to_bits() == syy.to_bits() {
                sxx
            } else {
                Float::sqrt(sxx) * Float::sqrt(syy)
            };
            let r = sxy / den;
            if (-1.0..=1.0).contains(&r) {
                r
            } else {
                $t::NAN
            }
        }

        /// The `lanes` rows that start at row `first`.
        fn rows(data: &[$t], row_len: usize, first: usize, lanes: usize) -> &[$t] {
            data.get(first * row_len..(first + lanes) * row_len)
                .unwrap_or(&[])
        }

        fn plain(v: &[$t]) -> bool {
            v.iter().all(|x| x.is_finite())
        }

        /// Writes the candidate results; a lane without a finite candidate runs `scalar`.
        fn fill(
            lanes: &mut [Result<$t, Error>],
            g: usize,
            got: Option<[$t; $n]>,
            scalar: impl Fn(usize) -> Result<$t, Error>,
        ) {
            for (i, slot) in lanes.iter_mut().enumerate() {
                *slot = match got.and_then(|r| r.get(i).copied()) {
                    Some(v) if v.is_finite() => Ok(v),
                    _ => scalar(g * $n + i),
                };
            }
        }

        pub(crate) fn mean(data: &[$t], row_len: usize, out: &mut [Result<$t, Error>]) {
            let count = count_of::<$t>(row_len);
            for (g, lanes) in out.chunks_mut($n).enumerate() {
                let d = rows(data, row_len, g * $n, lanes.len());
                let got = match count {
                    Some(n) if lanes.len() == $n && plain(d) => {
                        // SAFETY: the dispatcher checked that the processor has AVX2.
                        Some(unsafe { mean_group(d, row_len, n) })
                    }
                    _ => None,
                };
                fill(lanes, g, got, |k| moments::mean(rows(data, row_len, k, 1)));
            }
        }

        pub(crate) fn weighted_mean(
            data: &[$t],
            weights: &[$t],
            row_len: usize,
            out: &mut [Result<$t, Error>],
        ) {
            for (g, lanes) in out.chunks_mut($n).enumerate() {
                let (d, w) = (
                    rows(data, row_len, g * $n, lanes.len()),
                    rows(weights, row_len, g * $n, lanes.len()),
                );
                let ok = lanes.len() == $n
                    && count_of::<$t>(row_len).is_some()
                    && plain(d)
                    && plain(w)
                    && w.iter().all(|&x| x >= 0.0);
                let got = if ok {
                    // SAFETY: the dispatcher checked that the processor has AVX2.
                    let total = unsafe { weight_totals(w, row_len) };
                    if total.iter().all(|&t| t > 0.0) {
                        // SAFETY: as above.
                        Some(unsafe { weighted_group(d, w, row_len, total) })
                    } else {
                        None
                    }
                } else {
                    None
                };
                fill(lanes, g, got, |k| {
                    moments::weighted_mean(rows(data, row_len, k, 1), rows(weights, row_len, k, 1))
                });
            }
        }

        pub(crate) fn pearson(x: &[$t], y: &[$t], row_len: usize, out: &mut [Result<$t, Error>]) {
            let count = count_of::<$t>(row_len);
            for (g, lanes) in out.chunks_mut($n).enumerate() {
                let (a, b) = (
                    rows(x, row_len, g * $n, lanes.len()),
                    rows(y, row_len, g * $n, lanes.len()),
                );
                let got = match count {
                    Some(n) if lanes.len() == $n && row_len >= 2 && plain(a) && plain(b) => {
                        // SAFETY: the dispatcher checked that the processor has AVX2.
                        let [sxy, sxx, syy] = unsafe { pearson_group(a, b, row_len, n) };
                        Some(core::array::from_fn(|i| {
                            let at = |s: &[$t; $n]| s.get(i).copied().unwrap_or($t::NAN);
                            pearson_value(at(&sxy), at(&sxx), at(&syy))
                        }))
                    }
                    _ => None,
                };
                fill(lanes, g, got, |k| {
                    correlation::pearson(rows(x, row_len, k, 1), rows(y, row_len, k, 1))
                });
            }
        }
    };
}

pub(super) mod f64k {
    avx2_kernels!(
        f64,
        __m256d,
        4,
        _mm256_add_pd,
        _mm256_sub_pd,
        _mm256_mul_pd,
        _mm256_div_pd,
        _mm256_set1_pd,
        _mm256_loadu_pd,
        _mm256_storeu_pd,
        _mm256_andnot_pd,
        _mm256_cmp_pd,
        _mm256_blendv_pd
    );
}

pub(super) mod f32k {
    avx2_kernels!(
        f32,
        __m256,
        8,
        _mm256_add_ps,
        _mm256_sub_ps,
        _mm256_mul_ps,
        _mm256_div_ps,
        _mm256_set1_ps,
        _mm256_loadu_ps,
        _mm256_storeu_ps,
        _mm256_andnot_ps,
        _mm256_cmp_ps,
        _mm256_blendv_ps
    );
}
