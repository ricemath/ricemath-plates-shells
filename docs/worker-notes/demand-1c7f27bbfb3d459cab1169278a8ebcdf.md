Continue the existing Ada series convergence implementation without changing its plan.
Reproduce the retained convergence assertion and compare the native Ada method with Rust.
Fix only the scoped implementation or tests needed to preserve the acceptance criteria.
Run focused Ada tests and the declared project gate; record results here.
Reproduced ST no convergence failure: test reset Growing at K mod 100, causing a legitimate small-term stop. Removed the reset and limited Float to 100 finite terms; retained 500 for Long_Float. Added exact ST example and A2 exception checks; completed Ada availability references. The isolated AUnit run also needs target/ada for its existing temporary fixture test.
