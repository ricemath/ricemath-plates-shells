#!/bin/sh
# Replay generated JavaScript number forms after the WebAssembly build.
node --test wasm/tests/number-forms.mjs
