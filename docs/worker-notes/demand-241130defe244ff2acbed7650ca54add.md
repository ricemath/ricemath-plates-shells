Port the dome and Levy public functions to the native Ada generic library.
Read the plan, source methods, existing Ada helpers, and replay tests first.
Write tests before implementation and preserve Rust checks and operation order.
Keep code changes in ada/ and run the declared project gate.
- 2026-12-15T09:49:40Z launcher: no commit for 60 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-241130defe244ff2acbed7650ca54add.md.
Tests now exercise all five fixture functions and mechanical properties; the build fails because the Dome and Levy packages do not yet exist.
