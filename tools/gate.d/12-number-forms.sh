#!/bin/sh
# The number forms: the exact input types and their unit tests, and the integration test of the types.
set -e
cargo test --offline --lib number
cargo test --offline --test number_types
