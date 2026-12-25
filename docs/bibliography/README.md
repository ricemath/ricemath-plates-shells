# Source and method register

Every public function shows where its method comes from and how it works inside. A gap stays visible until it is closed.

Files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind` is published, textbook, derived, definition, algorithm, constants or same-as (`of` = the plain function; no refs).
- `../methods/<module>.md`: a section for each function that is not same-as. The anchor is the heading in lower case, with `::` and spaces as `-`.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt` holds the names at the start; it only gets shorter.
- `modules.txt`: the modules of `src/` that the check covers.
- `works.bib`, `../pages/bibliography.md`, the `# References` part of each rustdoc, the Sources line of `../pages/functions.md` and one README line are written by `python3 -I tools/bibliography.py --write`. Do not edit them by hand.

A function is complete when it is: `definition` (its section has a `**Definition.**` paragraph) or `derived` (its section has a `**Derivation.**` paragraph with a full derivation from stated starting equations); or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.

`python3 -I tools/bibliography.py --check` runs in the gate. The tests are in `tests/bibliography/`.
