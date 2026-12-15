I will port the annular plate functions to the existing generic Ada library.
I will write fixture replay and Rust parity tests before implementing the package.
I will preserve the Rust checks and arithmetic order, and edit Ada files only apart from these required notes.
I will run focused Ada checks and the declared project gate before handing in the work.
The existing Ada replay and logarithm helper cover the shared needs; the annular test now covers all fixture groups and Rust properties in both precisions.
The new tests first failed because the annular package did not exist. Both functions now follow the Rust operation order; focused compilation is running with warnings as errors.
Focused Ada compilation now passes after adding helper declarations and ordering the bodies. The AUnit suite and full project gate are running.
All seven AUnit groups pass, including 3,872 annular fixture rows and properties in Float and Long_Float. The full gate has passed provenance, fixtures, specs, and formatting and is checking the other bindings.
