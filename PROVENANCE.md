# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors); route X values of the Navier series |
| Timoshenko and Woinowsky-Krieger, Theory of Plates and Shells | as published | book (cite, no text copied) | text | the methods; not read for the seed (`read: none`), not on the machine of the seed session |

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

## Citation details

| Source | Locator | Read | Use |
|---|---|---|---|
| Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells* | missing | none | Named by the specifications for the plate and shell methods; no book text was read. |
| mpmath 1.4.1 | missing | none | Computed reference values only; library source text was not read. |
| numpy 2.5.5 | missing | none | Computed mirror and comparison values only; library source text was not read. |
