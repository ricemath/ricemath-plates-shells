#!/bin/sh
# Number type unit and integration checks, plus generated number-form consistency.
set -e
cargo test --offline --lib number
cargo test --offline --test number_types
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
