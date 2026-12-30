# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors); route X values of the Navier series |
| Timoshenko and Woinowsky-Krieger, Theory of Plates and Shells | as published | book (cite, no text copied) | text | the methods; not read for the seed (`read: none`), not on the machine of the seed session |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public reference | Interoperability facts only; no documentation text used | no text read (`read: none`), locator missing | Used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
| mpmath / numpy (expansion oracle environment) | 1.3.0 / 2.3.5 | BSD-3-Clause | values only; no source text read | independent annular boundary solves, numerical quadrature, and float32 input rounding |
<!-- parts -->

## Citations

| Source | Locator | Read |
|---|---|---|
| Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells* | the whole book; no chapter or page is cited | none |
| mpmath 1.4.1 | documentation, for reference values only | none (source code not read) |
| numpy 2.5.5 | documentation, for reference values only | none (source code not read) |

`none` means that no text of the source was read to write the method.

The Rust code is written new from the mathematics: the axisymmetric plate equation
`D (1/r) d/dr (r d/dr ((1/r) d/dr (r w'))) = q` with its shear from statics, the slope form
`phi = w'` = particular + `c1 rho + c2 / rho` with the edge conditions, the Navier double sine
series, the Levy single series with the exact term solution, the membrane equilibrium of a shell of
revolution (`N_phi / r1 + N_theta / r2 = p_n` and the cap equilibrium), and the decaying solution of
`D w'''' + (E h / R^2) w = 0`. The closed forms of the stubs were derived in the seed session from these
relations and each one was checked against an independent mpmath route (`PLAN.md`, route S) before it
was written in a stub.

The oracle Python environment (mpmath 1.4.1, numpy 2.5.5) is the owner-approved oracle environment of
2026-11-30. Its packages were called for values only; their source was not read to write the Rust code.
The other packages of that environment (scipy, fluids, ht, gsw, acoustics, miepython) were not used:
none of them computes plate or shell values.

No code of another plate, shell or finite element program was read or copied for this repository. No
content of a design code (AISC, ACI, Eurocode, ASCE 7, ISO) is used (owner decision D13).

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library or
of Numerical Recipes while writing this repository. Nothing was downloaded.

Annular expansion: direct integration of the axisymmetric Kirchhoff equation and its edge
conditions (`src/annular_edges.rs`); method citation `read: none`, `locator: missing`.
No book, paper or outside program was used. The new oracle uses mpmath 1.3.0 and numpy 2.3.5
for values only, with versions recorded in generated headers.

Off-centre circular point load (`src/circular_offcentre.rs`): derived from the plate equation by Fourier series; no text source was read; method citation `read: none`, `locator: missing`. The reference generator `tools/oracle/gen_circular_offcentre.py` uses mpmath only as a value source.
