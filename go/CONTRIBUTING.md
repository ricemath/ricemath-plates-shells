# Contributing to platesshells

The Go code is a port. The behaviour comes from the Rust crate and from `spec/` in this repository. A change starts there, not in `go/`.

## Test

Run the tests of the module from `go/`:

```sh
go test ./...
```

Run everything from the repository root:

```sh
tools/gate.sh
```

The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in `.golangci.yml`. The module uses the standard library only: add no `require` line and no `go.sum`.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` of the repository. Do not edit them. The gate checks that they are equal.

## Problems

Report problems at https://github.com/ricemath/ricemath-plates-shells/issues.
