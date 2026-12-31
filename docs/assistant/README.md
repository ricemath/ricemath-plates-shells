# Assistant function catalog

`functions.json` describes the 27 plain public functions of `pyrmathplatesshells`.
The Python package contains an identical `assistant.json`, readable with
`importlib.resources.files("pyrmathplatesshells").joinpath("assistant.json")`.
The `_f32` alternatives are listed as forms, rather than separate search results.
Python accepts uncertain inputs through the same plain function names where supported.

The descriptions and input meanings come from [the function pages](../pages/functions.md),
[the Python API](../python.md), the corresponding `spec/` files, and the method sections
named in [the function bibliography](../bibliography/functions.toml).
`derivation` means the local method derivation, rather than an unread external reference.
`definition` is used for the small-term stopping rule. No new external source was read.

Examples use newtons, metres, pascals and radians. Moment per unit length is expressed in
newtons; membrane and shear forces per unit length are newtons per metre. A record or pair
with different dimensions spells out its component units. The unit `1` is dimensionless,
including support selectors and counts. Mechanics results are records of the documented
Python fields; series results are pairs `[sum, terms]`. The series example's term object
`{"first": 1.0, "ratio": 0.5}` describes the callback `lambda k: 1.0 * 0.5**k`.
The small-term stop is a stopping rule, not a proof of convergence.

`questions.tsv` has one ordinary-language question per function, covering all seven groups.
The checker uses the supplied word-search weights and checks the first three matches.
Change a summary or its alternative names if a question fails.

After building the C library, regenerate examples and the installed copy with:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathplatesshells --write
```

Check examples, coverage, and search without writing files:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathplatesshells --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathplatesshells
```

The self-test removes one function, corrupts one result, and asks an unmatched question.
The gate also opens the resource through the installed wheel in
`python/tests/test_assistant.py::test_assistant_resource`.
