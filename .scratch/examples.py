"""Example programs for the doc examples: name -> (imports, body lines, fallible)."""

D = "let data = [4.0_f64, 1.0, 3.0, 2.0];"
M = "let mut data = [4.0_f64, 1.0, 3.0, 2.0];"
X = "let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];"
Y = "let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];"
T = "let table = [[3_u64, 1], [1, 3]];"
W = "let weights = [1.0_f64, 1.0, 1.0, 5.0];"
WM = "let mut weights = [1.0_f64, 1.0, 1.0, 5.0];"
G = "let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];"


def p(expr: str) -> str:
    """Return a println line for the expression."""
    return f'println!("{{}}", {expr});'


EX = {
    "quick_start_result": (
        "Bias, QuantileType, mean, median, quantile, variance",
        [
            M,
            "let average = mean(&data)?;",
            "let sample_variance = variance(&data, Bias::Corrected)?;",
            "let center = median(&mut data)?;",
            "let upper_quartile = quantile(&mut data, 0.75, QuantileType::Type7)?;",
            'println!("mean = {average}");',
            'println!("variance = {sample_variance}");',
            'println!("median = {center}");',
            'println!("upper quartile = {upper_quartile}");',
        ],
        True,
    ),
    "quick_start_error": (
        "mean",
        [
            "let data = [1.0_f64, f64::NAN, 3.0];",
            "match mean(&data) {",
            '    Ok(value) => println!("mean = {value}"),',
            '    Err(error) => println!("error: {error}"),',
            "}",
        ],
        False,
    ),
    "sort_values": (
        "sort_values",
        [
            "let mut data = [3.0_f64, 1.0, 2.0];",
            "sort_values(&mut data)?;",
            'println!("{data:?}");',
        ],
        True,
    ),
    "median": ("median", [M, p("median(&mut data)?")], True),
    "rank": (
        "TieMethod, rank",
        [
            "let data = [10.0_f64, 20.0, 10.0, 30.0];",
            "let mut order = [0_usize; 4];",
            "let mut out = [0.0_f64; 4];",
            "rank(&data, TieMethod::Average, &mut order, &mut out)?;",
            'println!("{out:?}");',
        ],
        True,
    ),
    "quantile": (
        "QuantileType, quantile",
        [M, p("quantile(&mut data, 0.75, QuantileType::Type7)?")],
        True,
    ),
    "quantile_sorted": (
        "QuantileType, quantile_sorted",
        [
            "let sorted = [1.0_f64, 2.0, 3.0, 4.0];",
            p("quantile_sorted(&sorted, 0.25, QuantileType::Type7)?"),
        ],
        True,
    ),
    "iqr": ("QuantileType, iqr", [M, p("iqr(&mut data, QuantileType::Type7)?")], True),
    "weighted_quantile": (
        "weighted_quantile",
        [
            "let mut data = [1.0_f64, 2.0, 3.0, 4.0];",
            WM,
            p("weighted_quantile(&mut data, &mut weights, 0.5)?"),
        ],
        True,
    ),
    "weighted_quantile_sorted": (
        "weighted_quantile_sorted",
        [
            "let sorted = [1.0_f64, 2.0, 3.0, 4.0];",
            W,
            p("weighted_quantile_sorted(&sorted, &weights, 0.5)?"),
        ],
        True,
    ),
    "weighted_median": (
        "weighted_median",
        [
            "let mut data = [1.0_f64, 2.0, 3.0, 4.0];",
            WM,
            p("weighted_median(&mut data, &mut weights)?"),
        ],
        True,
    ),
    "mean": ("mean", [D, p("mean(&data)?")], True),
    "variance": ("Bias, variance", [D, p("variance(&data, Bias::Corrected)?")], True),
    "skewness": (
        "Bias, skewness",
        ["let data = [1.0_f64, 2.0, 3.0, 10.0];", p("skewness(&data, Bias::Biased)?")],
        True,
    ),
    "kurtosis": (
        "Bias, kurtosis",
        ["let data = [1.0_f64, 2.0, 3.0, 4.0, 10.0];", p("kurtosis(&data, Bias::Biased)?")],
        True,
    ),
    "weighted_mean": ("weighted_mean", [D, W, p("weighted_mean(&data, &weights)?")], True),
    "weighted_variance": (
        "weighted_variance",
        [D, W, p("weighted_variance(&data, &weights)?")],
        True,
    ),
    "weighted_variance_frequency": (
        "weighted_variance_frequency",
        [
            D,
            "let weights = [1.0_f64, 2.0, 2.0, 3.0];",
            p("weighted_variance_frequency(&data, &weights)?"),
        ],
        True,
    ),
    "weighted_variance_reliability": (
        "weighted_variance_reliability",
        [
            D,
            "let weights = [1.0_f64, 2.0, 2.0, 3.0];",
            p("weighted_variance_reliability(&data, &weights)?"),
        ],
        True,
    ),
    "trimmed_mean": ("trimmed_mean", [G, p("trimmed_mean(&mut data, 0.2)?")], True),
    "winsorized_mean": ("winsorized_mean", [G, p("winsorized_mean(&mut data, 0.2)?")], True),
    "hodges_lehmann": (
        "hodges_lehmann",
        [D, "let mut scratch = [0.0_f64; 10];", p("hodges_lehmann(&data, &mut scratch)?")],
        True,
    ),
    "hodges_lehmann_shift": (
        "hodges_lehmann_shift",
        [
            "let x = [5.0_f64, 6.0, 7.0];",
            "let y = [1.0_f64, 2.0, 4.0];",
            "let mut scratch = [0.0_f64; 9];",
            p("hodges_lehmann_shift(&x, &y, &mut scratch)?"),
        ],
        True,
    ),
    "mad": (
        "mad",
        [G, "let mut scratch = [0.0_f64; 5];", p("mad(&mut data, &mut scratch)?")],
        True,
    ),
    "mad_normal": (
        "mad_normal",
        [G, "let mut scratch = [0.0_f64; 5];", p("mad_normal(&mut data, &mut scratch)?")],
        True,
    ),
    "sn": (
        "sn",
        [
            "let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];",
            "let mut scratch = [0.0_f64; 10];",
            p("sn(&data, &mut scratch)?"),
        ],
        True,
    ),
    "qn": (
        "qn",
        [
            "let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];",
            "let mut scratch = [0.0_f64; 10];",
            p("qn(&data, &mut scratch)?"),
        ],
        True,
    ),
    "mann_whitney": (
        "Alternative, Method, mann_whitney",
        [
            "let x = [1.1_f64, 2.3, 3.2];",
            "let y = [4.5_f64, 5.1, 6.7, 7.2];",
            "let mut scratch = [0.0_f64; 12];",
            (
                "let result = mann_whitney("
                "&x, &y, Alternative::TwoSided, Method::Exact, false, &mut scratch)?;"
            ),
            'println!("U = {}", result.statistic);',
            'println!("p-value = {}", result.p_value);',
        ],
        True,
    ),
    "wilcoxon": (
        "Alternative, Method, ZeroMethod, wilcoxon",
        [
            "let differences = [1.5_f64, -0.5, 2.5, 3.0, -1.0, 4.0];",
            "let mut scratch = [0.0_f64; 16];",
            (
                "let result = wilcoxon(&differences, ZeroMethod::Wilcox, Alternative::TwoSided, "
                "Method::Exact, false, &mut scratch)?;"
            ),
            'println!("T+ = {}", result.statistic);',
            'println!("p-value = {}", result.p_value);',
        ],
        True,
    ),
    "fisher_exact": (
        "Alternative, fisher_exact",
        [
            T,
            "let result = fisher_exact::<f64>(table, Alternative::TwoSided)?;",
            'println!("odds ratio = {}", result.statistic);',
            'println!("p-value = {}", result.p_value);',
        ],
        True,
    ),
    "fisher_conditional_odds_ratio": (
        "fisher_conditional_odds_ratio",
        [T, p("fisher_conditional_odds_ratio::<f64>(table)?")],
        True,
    ),
    "fisher_odds_ratio_interval": (
        "Alternative, fisher_odds_ratio_interval",
        [
            T,
            (
                "let (lower, upper) = "
                "fisher_odds_ratio_interval::<f64>(table, 0.95, Alternative::TwoSided)?;"
            ),
            'println!("lower = {lower}");',
            'println!("upper = {upper}");',
        ],
        True,
    ),
    "pearson": ("pearson", [X, Y, p("pearson(&x, &y)?")], True),
    "spearman": (
        "spearman",
        [X, Y, "let mut scratch = [0.0_f64; 15];", p("spearman(&x, &y, &mut scratch)?")],
        True,
    ),
    "kendall_tau_b": ("kendall_tau_b", [X, Y, p("kendall_tau_b(&x, &y)?")], True),
    "kendall_tau_b_merge": (
        "kendall_tau_b_merge",
        [X, Y, "let mut scratch = [0.0_f64; 15];", p("kendall_tau_b_merge(&x, &y, &mut scratch)?")],
        True,
    ),
    "pearson_test": (
        "Alternative, pearson_test",
        [
            X,
            Y,
            "let result = pearson_test(&x, &y, Alternative::TwoSided)?;",
            'println!("r = {}", result.statistic);',
            'println!("p-value = {}", result.p_value);',
        ],
        True,
    ),
    "spearman_test": (
        "Alternative, spearman_test",
        [
            X,
            Y,
            "let mut scratch = [0.0_f64; 15];",
            "let result = spearman_test(&x, &y, Alternative::TwoSided, &mut scratch)?;",
            'println!("rho = {}", result.statistic);',
            'println!("p-value = {}", result.p_value);',
        ],
        True,
    ),
    "from_number": (
        "QuantileType",
        [
            'println!("{:?}", QuantileType::from_number(7));',
            'println!("{:?}", QuantileType::from_number(10));',
        ],
        False,
    ),
    "number": ("QuantileType", ['println!("{}", QuantileType::Type7.number());'], False),
    "from_f64": ("Float", [p("<f32 as Float>::from_f64(0.1)")], False),
    "to_f64": ("Float", [p("Float::to_f64(0.5_f32)")], False),
    "abs": ("Float", [p("Float::abs(-2.5_f64)")], False),
    "min": ("Float", [p("Float::min(2.0_f64, 3.0)")], False),
    "max": ("Float", [p("Float::max(2.0_f64, 3.0)")], False),
    "floor": ("Float", [p("Float::floor(2.7_f64)")], False),
    "mul_add": ("Float", [p("Float::mul_add(2.0_f64, 3.0, 4.0)")], False),
    "sqrt": ("Float", [p("Float::sqrt(9.0_f64)")], False),
    "exp": ("Float", [p("Float::exp(1.0_f64)")], False),
    "ln": ("Float", [p("Float::ln(10.0_f64)")], False),
    "ln_gamma": ("Float", [p("Float::ln_gamma(5.0_f64)")], False),
    "erfc": ("Float", [p("Float::erfc(1.0_f64)")], False),
    "total_cmp": ("Float", ['println!("{:?}", Float::total_cmp(&1.0_f64, &2.0));'], False),
    "is_nan": ("Float", [p("Float::is_nan(f64::NAN)")], False),
    "is_finite": ("Float", [p("Float::is_finite(f64::INFINITY)")], False),
}
