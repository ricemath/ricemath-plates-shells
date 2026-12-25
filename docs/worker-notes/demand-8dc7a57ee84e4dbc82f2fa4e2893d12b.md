Plan: check header for circular_offcentre; add capi export, then languages. Start 14:02:43
capi lib.rs export added (outo kind); next: header gen, capi test, then languages
C export + capi/tests/circular_offcentre.rs pass; committed. next: languages (check navier_point as model)
matlab+keep generated, committed. next csharp, python, java...
python ctypes done+tested (pyo3 module open). next csharp
csharp done (tests pass). next java, perl, r, fortran, cobol, xll, docs
java done; remaining perl r fortran cobol xll docs
perl written, not run (no FFI::Platypus). next r fortran cobol xll docs
final: C, C#, Java, Python(ctypes), MATLAB gen, Perl done; R, Fortran, COBOL, XLL, pyo3, docs pages open. Tests run: capi circular_offcentre, python test_offcentre, C# tests, Java BindingTest
