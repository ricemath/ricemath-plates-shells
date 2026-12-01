# tools/oracle

Python tools that make the fixtures. They need mpmath and numpy (the owner-approved oracle environment
`ricemath-oracles`; no other virtual environment). The gate does not run them; it checks their output with
`tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | Route O (each stated closed form or partial sum in mpmath at 60 digits, with the scale of each value) and route S (an independent mpmath calculation: the biharmonic general solution with `mpmath.lu_solve` and `mpmath.diff` for the axisymmetric plates, the Levy constants by `mpmath.lu_solve`, the Navier sum in the other order at 80 digits, the cap equilibrium by `mpmath.quad` and the Laplace equation for the membranes, the decaying basis of the cylinder). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the method of the seed code and of each stub module doc. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The cases, the input error rows and the tolerance factors; route X (numpy float64 of the Navier sum). Writes `cases.tsv`, `cases_f32.tsv` and `MANIFEST`. It stops when routes O and S differ or when the oracle or the mirror gives no finite value. |

Run from the repository root (about 80 seconds):

```
nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
