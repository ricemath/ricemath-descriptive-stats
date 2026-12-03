"""Print the same results and error detail as the C example; see docs/python.md."""

import sys

import ricemath_stats as stats


def main() -> None:
    """Compute five statistics and show an invalid quantile code."""
    data = [4.0, 1.0, 3.0, 2.0]
    sys.stdout.write(f"mean_f32: {stats.mean_f32(data):.6g}\n")
    sys.stdout.write(f"quantile: {stats.quantile(data, 0.75, 6):.15g}\n")
    sys.stdout.write(f"trimmed_mean: {stats.trimmed_mean(data, 0.25):.15g}\n")
    sys.stdout.write(f"mad: {stats.mad(data, [0.0] * len(data)):.15g}\n")
    result = stats.fisher_exact([[1, 9], [11, 3]], stats.Alternative.TWO_SIDED)
    sys.stdout.write(f"fisher_exact: {result.statistic:.15g} {result.p_value:.15g}\n")
    try:
        stats.quantile(data, 0.75, 9)
    except stats.InvalidInputError as error:
        sys.stdout.write(
            f"error: code={error.status} kind={error.kind} name={error.kind_name} "
            f"position={error.position} field={error.name} reason={error.reason}\n"
        )
    else:
        message = "invalid quantile code did not raise InvalidInputError"
        raise AssertionError(message)


if __name__ == "__main__":
    main()
