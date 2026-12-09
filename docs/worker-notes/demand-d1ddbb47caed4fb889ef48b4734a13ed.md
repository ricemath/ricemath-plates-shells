# Notes demand-d1ddbb47
- Plan: replace old pypa/gh-action-pypi-publish pin with 7245906f in .github/workflows/wheels.yml.
- Add tools/check_action_pins.py (--self-test), call it from tools/gate.sh.
- Run gate, actionlint, git grep check.
