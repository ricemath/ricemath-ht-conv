# Changelog

All notable changes to this module are in this file.
The form follows https://keepachangelog.com/en/1.1.0/.

Each release is the git tag `go/v<version>`, for example `go/v0.1.1`.

## [0.1.1]

First Go release.

### Added

- 54 correlation functions, a port of the Rust crate: internal flow, flat plates, cylinders and spheres, natural convection, enclosures, annuli and tube banks.
- The types `Estimate`, `HeatFlow` and `TubeLayout`, and the constant `Version`.
- The errors `ErrInvalidInput`, `ErrNoValue` and `ErrOutOfRange`, with their concrete types.
