# Contributing to htconv

The Go code is a port. The behaviour comes from the Rust crate and from `spec/` in this repository. A change starts there. Then change the Go code to match.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for all checks. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The lint settings are in [.golangci.yml](.golangci.yml). The code uses the standard library only. Do not add a `require` line.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-ht-conv/issues.
