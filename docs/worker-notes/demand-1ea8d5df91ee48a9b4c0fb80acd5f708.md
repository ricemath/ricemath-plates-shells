Fix of post-check findings: ruff ALL and format in python/ were red (COM812, ANN401, format) in python/tests/test_uncertain.py.
Fixed with ruff --fix, format, and object types in invoke(). Moved the stray root file msg.txt into docs/worker-notes/.
Checked: ruff check and format --check with tools/lint/ruff.toml are clean; python/tests/test_uncertain.py passes (5 tests).
