# Gate step: one lint script for the languages other than Rust and Python, and its test.
step "Lint script: every language, and the script test"
sh tools/lint.sh --all
sh tools/lint/test_lint_script.sh
