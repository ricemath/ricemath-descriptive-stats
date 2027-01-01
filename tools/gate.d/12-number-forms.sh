step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
# The C forms (_ratio and _i64): capi/src/forms.rs and its list.
python3 -I tools/gen_capi_forms.py --check
# The exact input numbers (src/number.rs): their unit tests and their doc examples.
cargo test --offline --locked --lib number
cargo test --offline --locked --doc ExactNumber
# The Python forms (python/pyrmathstats/_forms.py): the table is written from the same list.
python3 -I tools/gen_python_forms.py --check

# Generated JavaScript forms and metadata-driven coverage.
python3 -I tools/gen_wasm_forms.py --check
node wasm/tests/number-forms.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm
