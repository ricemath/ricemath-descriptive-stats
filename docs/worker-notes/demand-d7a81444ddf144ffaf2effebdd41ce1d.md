start: check state of docs/number-forms.tsv and capi generator; then implement C forms.
plan: tools/gen_capi_forms.py writes capi/src/forms.rs (+docs/c-number-forms.tsv) for 8 scalar-only fns; gen_capi.py reads forms.rs; then tests, docs, other-lang lists
done: generator+forms.rs+header build OK. next: fmt, clippy, tests, docs, other-language lists
done: capi tests pass+clippy clean. next: gate.d, api_names FORMS, docs, tail lists of other languages
done: kotlin/php/swift/keep gens. next: cargo tests workspace subset, other-language tests (java perl csharp fortran cobol excel-xll r matlab python wasm go), docs
done: check_language_functions, tests/language_coverage. next: docs c-api.md + capi/README.md, then perl/java/csharp/fortran/excel-xll/python/wasm readers
