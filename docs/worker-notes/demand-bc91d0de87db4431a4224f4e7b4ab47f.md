I will inspect the plan and existing Python bindings for the Levy, membrane and Navier functions.
I will preserve the task plan and limit implementation changes to the four named Python files.
I will verify Rust core bit results, error details, Python lint and formatting, and the repository gate.
The launcher handles commits; this run will leave verified changes on disk.
The merged Python implementation already contains all exports and stubs; lint and formatting pass. Building the C library and Rust replay results before running the focused tests.
