# pyrmathplatesshells

Thin plate and shell mechanics for Python: circular, annular and rectangular plates (Navier and Levy
series), pressure vessels, domes, roofs and long cylinder edge bending. The package calls the C library
of `ricemath-plates-shells` through `ctypes`; each platform wheel holds that library in
`pyrmathplatesshells/_lib/`. It has no runtime dependency.

```sh
pip install pyrmathplatesshells
```

```python
import pyrmathplatesshells
```

Source, documentation and the Rust crate: <https://github.com/ricemath/ricemath-plates-shells-rust>.
Licence: MIT OR Apache-2.0.
