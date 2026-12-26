"""Write one C example, with its printed output, in each C page section that has none.

Run: python3 tools/pagegen/c_examples.py
It compiles the examples as one program (like capi/tests/page_examples.rs) and puts the real output
on the page. It needs `cc`, the header and the built static library of the C package.
"""

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs/c-api.md"

DATA = "double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};\n"
XY = (
    "double x[] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};\n"
    "double y[] = {2.1, 3.9, 6.2, 7.8, 10.1, 12.2};\n"
)
EDGES = "double edges[] = {0.0, 4.0, 8.0, 12.0};\n"
HEAD = "RmStatsErrorDetail detail = {0};\n"
CDF = "double c[] = {0.1, 0.25, 0.4, 0.55, 0.7, 0.9};\n"
SAMPLE_Y = "double y[] = {1.5, 2.5, 4.5, 6.5, 8.5, 11.0};\n"


def hist(call: str, tail: str) -> str:
    """Build a histogram example; declare only what the call names."""
    decl = DATA
    decl += EDGES if "edges" in call else ""
    decl += "size_t counts[3] = {0};\n"
    decl += "double dens[3] = {0.0};\n" if "dens" in call else ""
    return decl + HEAD + call + tail


def one(fn: str, args: str, fmt: str = "%.15g") -> str:
    """Build an example for a function with one double output named `v`."""
    return (
        DATA + "double v = 0.0;\n" + HEAD
        + f"if ({fn}({args}, &v, &detail) == RM_STATS_OK) {{ printf(\"{fmt}\\n\", v); }}\n"
    )


def acf(fn: str) -> str:
    """Build a series example."""
    return (
        DATA + "double out[3] = {0.0};\n" + HEAD
        + f"if ({fn}(d, 10, 2, out, 3, &detail) == RM_STATS_OK) {{\n"
        + '    printf("%.15g %.15g %.15g\\n", out[0], out[1], out[2]);\n}\n'
    )


def test2(call: str) -> str:
    """Build a two-sample test example."""
    return (
        DATA + SAMPLE_Y + "double scratch[128] = {0.0};\nRmStatsTestResult out = {0.0, 0.0};\n" + HEAD
        + call + 'if (code == RM_STATS_OK) { printf("%.15g %.15g\\n", out.statistic, out.p_value); }\n'
    )


def cdf1(call: str, need_scratch: bool) -> str:
    """Build a one-sample ECDF test example."""
    return (
        CDF + ("double scratch[128] = {0.0};\n" if need_scratch else "")
        + "RmStatsTestResult out = {0.0, 0.0};\n" + HEAD
        + call + 'if (code == RM_STATS_OK) { printf("%.15g %.15g\\n", out.statistic, out.p_value); }\n'
    )


EXAMPLES = {
    "linear_fit": XY + "RmStatsLineFit out;\n" + HEAD
    + "if (rm_stats_linear_fit(x, 6, y, 6, &out, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g %.15g\\n", out.slope, out.intercept, out.r_squared);\n}\n',
    "linear_fit_weighted": XY + "double w[] = {1.0, 1.0, 2.0, 2.0, 1.0, 1.0};\nRmStatsLineFit out;\n" + HEAD
    + "if (rm_stats_linear_fit_weighted(x, 6, y, 6, w, 6, &out, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g\\n", out.slope, out.intercept);\n}\n',
    "linear_fit_origin": XY + "RmStatsOriginFit out;\n" + HEAD
    + "if (rm_stats_linear_fit_origin(x, 6, y, 6, &out, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g\\n", out.slope, out.r_squared);\n}\n',
    "linear_band": XY + "RmStatsBand out;\n" + HEAD
    + "if (rm_stats_linear_band(x, 6, y, 6, 3.5, 0.95, &out, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g %.15g\\n", out.estimate, out.conf_lower, out.conf_upper);\n}\n',
    "poly_fit": XY + "double work[64] = {0.0};\ndouble coef[3] = {0.0};\ndouble se[3] = {0.0};\nRmStatsFitSummary out;\n" + HEAD
    + "if (rm_stats_poly_fit(x, 6, y, 6, 2, 0.0, work, 64, coef, 3, se, 3, &out, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g %.15g %.15g\\n", coef[0], coef[1], coef[2], out.r_squared);\n}\n',
    "multi_fit": XY.split("double y")[0].replace(XY.split("double y")[0], "") + "double y" + XY.split("double y")[1]
    + "double design[] = {1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 4.0, 1.0, 5.0, 1.0, 6.0};\n"
    + "double work[64] = {0.0};\ndouble coef[2] = {0.0};\ndouble se[2] = {0.0};\nRmStatsFitSummary out;\n" + HEAD
    + "if (rm_stats_multi_fit(design, 12, 2, y, 6, work, 64, coef, 2, se, 2, &out, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g %.15g\\n", coef[0], coef[1], out.r_squared);\n}\n',
    "theil_sen": XY + "double work[64] = {0.0};\nRmStatsTheilSen out;\n" + HEAD
    + "if (rm_stats_theil_sen(x, 6, y, 6, 0.9, work, 64, &out, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g\\n", out.slope, out.intercept);\n}\n',
    "histogram_counts": hist(
        "size_t inside = 0;\nif (rm_stats_histogram_counts(d, 10, edges, 4, counts, 3, &inside, &detail) == RM_STATS_OK) {\n",
        '    printf("%zu %zu %zu %zu\\n", counts[0], counts[1], counts[2], inside);\n}\n',
    ),
    "histogram_density": hist(
        "if (rm_stats_histogram_density(d, 10, edges, 4, counts, 3, dens, 3, &detail) == RM_STATS_OK) {\n",
        '    printf("%.15g %.15g %.15g\\n", dens[0], dens[1], dens[2]);\n}\n',
    ),
    "histogram_equal_counts": hist(
        "size_t inside = 0;\nif (rm_stats_histogram_equal_counts(d, 10, 0.0, 12.0, 3, counts, 3, &inside, &detail) == RM_STATS_OK) {\n",
        '    printf("%zu %zu %zu %zu\\n", counts[0], counts[1], counts[2], inside);\n}\n',
    ),
    "histogram_equal_density": hist(
        "if (rm_stats_histogram_equal_density(d, 10, 0.0, 12.0, 3, counts, 3, dens, 3, &detail) == RM_STATS_OK) {\n",
        '    printf("%.15g %.15g %.15g\\n", dens[0], dens[1], dens[2]);\n}\n',
    ),
    "histogram_weighted": DATA + EDGES + "double w[] = {1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0};\ndouble sums[3] = {0.0};\ndouble total = 0.0;\n" + HEAD
    + "if (rm_stats_histogram_weighted(d, 10, w, 10, edges, 4, sums, 3, &total, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g %.15g %.15g\\n", sums[0], sums[1], sums[2], total);\n}\n',
    "histogram_weighted_density": DATA + EDGES + "double w[] = {1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0};\ndouble dens[3] = {0.0};\n" + HEAD
    + "if (rm_stats_histogram_weighted_density(d, 10, w, 10, edges, 4, dens, 3, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g %.15g\\n", dens[0], dens[1], dens[2]);\n}\n',
    "bin_width_sturges": one("rm_stats_bin_width_sturges", "d, 10"),
    "bin_width_scott": one("rm_stats_bin_width_scott", "d, 10"),
    "bin_width_freedman_diaconis": one("rm_stats_bin_width_freedman_diaconis", "d, 10"),
    "bandwidth_scott": one("rm_stats_bandwidth_scott", "d, 10"),
    "bandwidth_silverman": one("rm_stats_bandwidth_silverman", "d, 10"),
    "kde_gaussian": one("rm_stats_kde_gaussian", "d, 10, 1.5, 6.0"),
    "kde_gaussian_cdf": one("rm_stats_kde_gaussian_cdf", "d, 10, 1.5, 6.0"),
    "autocovariance_biased": acf("rm_stats_autocovariance_biased"),
    "autocovariance_unbiased": acf("rm_stats_autocovariance_unbiased"),
    "autocorrelation_biased": acf("rm_stats_autocorrelation_biased"),
    "autocorrelation_unbiased": acf("rm_stats_autocorrelation_unbiased"),
    "ljung_box": one("rm_stats_ljung_box", "d, 10, 2"),
    "kolmogorov_sf": "double v = 0.0;\n" + HEAD
    + 'if (rm_stats_kolmogorov_sf(1.2, &v, &detail) == RM_STATS_OK) { printf("%.15g\\n", v); }\n',
    "kuiper_sf": "double v = 0.0;\n" + HEAD
    + 'if (rm_stats_kuiper_sf(1.2, &v, &detail) == RM_STATS_OK) { printf("%.15g\\n", v); }\n',
    "kolmogorov_exact_sf": "double scratch[128] = {0.0};\ndouble v = 0.0;\n" + HEAD
    + 'if (rm_stats_kolmogorov_exact_sf(10, 0.4, scratch, 128, &v, &detail) == RM_STATS_OK) { printf("%.15g\\n", v); }\n',
    "anderson_darling_sf": "double v = 0.0;\n" + HEAD
    + 'if (rm_stats_anderson_darling_sf(1.5, 1, &v, &detail) == RM_STATS_OK) { printf("%.15g\\n", v); }\n',
    "anderson_darling_sf_at": "double v = 0.0;\n" + HEAD
    + 'if (rm_stats_anderson_darling_sf_at(1.5, 1, 0.5, &v, &detail) == RM_STATS_OK) { printf("%.15g\\n", v); }\n',
    "ks_one_sample": cdf1(
        "int32_t code = rm_stats_ks_one_sample(c, 6, 0, scratch, 128, &out, &detail);\n", True
    ),
    "kuiper_one_sample": cdf1("int32_t code = rm_stats_kuiper_one_sample(c, 6, &out, &detail);\n", False),
    "anderson_darling_one_sample": cdf1(
        "int32_t code = rm_stats_anderson_darling_one_sample(c, 6, &out, &detail);\n", False
    ),
    "ks_two_sample": test2("int32_t code = rm_stats_ks_two_sample(d, 10, y, 6, 0, scratch, 128, &out, &detail);\n"),
    "kuiper_two_sample": test2("int32_t code = rm_stats_kuiper_two_sample(d, 10, y, 6, scratch, 128, &out, &detail);\n"),
    "anderson_darling_k_sample": DATA.replace("double d[]", "double pool[]").replace("}", ", 1.5, 2.5, 4.5, 6.5, 8.5, 11.0}")
    + "size_t sizes[] = {10, 6};\ndouble scratch[128] = {0.0};\nRmStatsAdK out;\n" + HEAD
    + "if (rm_stats_anderson_darling_k_sample(pool, 16, sizes, 2, scratch, 128, &out, &detail) == RM_STATS_OK) {\n"
    + '    printf("%.15g %.15g\\n", out.statistic, out.p_value);\n}\n',
}


def run(order: list[str]) -> list[str]:
    """Compile every example in one program and return the output of each."""
    program = '#include "ricemath_descriptive_stats.h"\n#include <stdio.h>\n\nint main(void)\n{\n'
    for i, name in enumerate(order):
        program += f'    printf("@@{i}\\n");\n    {{\n'
        program += "".join(f"        {line}\n" for line in EXAMPLES[name].splitlines())
        program += "    }\n"
    program += "    return 0;\n}\n"
    out_dir = Path(tempfile.mkdtemp(prefix="c_examples_", dir=ROOT / "target"))
    src, exe = out_dir / "p.c", out_dir / "p"
    src.write_text(program, encoding="utf-8")
    libs = sorted((ROOT / "target/release").glob("libricemath_descriptive_stats_capi.a"))
    cmd = ["cc", "-std=c99", "-I", str(ROOT / "capi/include"), str(src), *map(str, libs), "-lm", "-lpthread", "-ldl", "-o", str(exe)]
    subprocess.run(cmd, check=True)
    got = subprocess.run([str(exe)], check=True, capture_output=True, text=True).stdout
    outs: list[str] = []
    for line in got.splitlines():
        if line.startswith("@@"):
            outs.append("")
        else:
            outs[-1] += ("\n" if outs[-1] else "") + line
    return outs


def main() -> None:
    """Fill the page."""
    text = PAGE.read_text(encoding="utf-8")
    order = []
    for part in text.split("\n### `")[1:]:
        name = part.split("`")[0]
        if name in EXAMPLES and "- **Example:**" not in part.split("\n### ")[0]:
            order.append(name)
    outs = run(order)
    for name, shown in zip(order, outs):
        head = f"### `{name}`\n"
        start = text.index(head)
        end = text.find("\n### ", start + 1)
        end = len(text) if end < 0 else end
        section = text[start:end].rstrip("\n")
        code = "\n".join(f"  {l}" if l else "" for l in EXAMPLES[name].splitlines())
        block = (
            "\n\n- **Example:**\n\n  ```c\n" + code + "\n  ```\n\n  The program prints:\n\n  ```text\n  "
            + shown.replace("\n", "\n  ") + "\n  ```\n"
        )
        text = text[:start] + section + block + text[end:]
    PAGE.write_text(text, encoding="utf-8")
    print("examples:", len(order))


if __name__ == "__main__":
    sys.exit(main())
