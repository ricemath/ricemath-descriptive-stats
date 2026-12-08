Feature: pyo3 package and exception classes equal to pyrmathstats._errors
  The step module is python/tests/test_bdd_pyo3_errors.py. pytest-bdd is not installed on the
  build machine, so each scenario is one pytest test named after it.

  Scenario: root workspace excludes the pyo3 package
    Given the root Cargo.toml with exclude = ["python/pyo3"] in [workspace]
    When the root workspace is resolved
    Then python/pyo3 is not a member of it

  Scenario: pyo3 package manifest is pinned and linted
    Given python/pyo3/Cargo.toml
    When it is read
    Then crate-type is ["cdylib"], pyo3 is pinned to one exact version with features abi3-py311 and extension-module, the crate is a path dependency, and the root lint tables are present

  Scenario: native pyo3 module imports
    Given the pyo3 package built
    When pyrmathstats._native_pyo3 is imported
    Then the import succeeds

  Scenario: pyo3 exception classes match the ctypes error classes
    Given python/pyrmathstats/_errors.py and the pyo3 module
    When each exception class is compared
    Then the name, the base classes, the field names and the status number are equal

  Scenario: each status maps to the same class
    Given each C status number that _errors.py maps to a class
    When the matching error is raised through the pyo3 module
    Then the raised class is the class that the ctypes layer raises for that status

  Scenario: row stays inside its file set
    Given the step module python/tests/test_bdd_pyo3_errors.py
    When it runs
    Then each test finishes in under 1 minute and git diff shows no change under src/, capi/, wasm/ or fixtures
