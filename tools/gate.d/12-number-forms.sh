#!/bin/sh
# Number type unit and integration checks, plus generated number-form consistency.
set -e
cargo test --offline --lib number
cargo test --offline --test number_types
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete

python3 -I tools/gen_capi_number_forms.py --check
cargo test --offline --locked -j 2 -p ricemath-plates-shells-capi --test number_forms --test number_forms_generated

python3 -I tools/gen_wasm_number_forms.py --check
node --test wasm/tests/number-forms.mjs

python3 -I tools/gen_python_number_forms.py --check
