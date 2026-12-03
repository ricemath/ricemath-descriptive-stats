"""Given the C ABI, verify the Python part-one interface and core results."""

import ricemath_stats


def test_package_exists() -> None:
    """Given the package, when imported, then the mean wrapper exists."""
    assert callable(ricemath_stats.mean)
