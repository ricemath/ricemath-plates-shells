# Worker notes: PLATES-REFACTORY-5 (go gocritic/govet sites)
Plan: find the 10 gocritic/govet findings in the 6 go/ files, fix them in code with the same arithmetic,
keep tools/lint/baseline.txt consistent (it has no go/ lines and the files hold no //nolint today).
Then run the Go lint steps and the gate.
- start: baseline.txt has no entries; go/ files have no //nolint markers. Running golangci-lint to see sites.
- the default go/.golangci.yml shows 0 issues; with all gocritic and govet checks on, exactly the 10 listed sites show.
- fixed 10 sites (paramTypeCombine x6, unnamedResult, weakCond, shadow x2); strict golangci-lint is clean on the 6 files, go test ok. Running the gate next.
