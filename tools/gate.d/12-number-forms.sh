step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
# The exact input numbers (src/number.rs): their unit tests and their doc examples.
cargo test --offline --locked --lib number
cargo test --offline --locked --doc ExactNumber
