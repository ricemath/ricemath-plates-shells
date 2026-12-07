# demand-daa3677c1c9e482bbd7c61e3925e3bdf
Task PLATES-CROSS-1-SVERIF: bindings::negative_radius_is_rejected_by_all_four_bindings fails under cross targets at tests/sverif.rs:922 (go probe).
Plan: read the test, find why the go probe fails under --target (likely builds a cdylib for the cross target and links host go against it), fix in tests/sverif.rs.
