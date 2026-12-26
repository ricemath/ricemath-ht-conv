# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files in `.github/workflows/` use the pinned template.
The source is ricemath/ricemath-roots at commit
`15fc77b485c44db343662499f8178473234f911f`.
The unchanged source files are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-ht-conv` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-ht-conv-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_ht_conv_capi` | all three |
| `LIB_HEADER` | `ricemath_htconv.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-ht-conv-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathhtconv` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` keeps the previous job without changes.
PyPI and `tools/gate.sh` check it.
The wheel builds stage the C library and replay `python/tests/test_replay.py`.
The replay uses `target/python/fixture_results.tsv` and requires the pyo3 module.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## Tests of the unpacked package

The jobs `native`, `musl` (Alpine) and `emulated` of `release-ci.yml` test the crate as a user gets it: `cargo package`, one `.crate` file, unpack, then `cargo test --release` there (`cross test --release` with `CROSS_CONFIG` = the full path of `.github/cross.toml` in `emulated`). The core crate is given by `--config "$LIB_CORE_PATCH"`, because cargo ignores `[patch.crates-io]` of a packaged manifest; the copy of `vendor/generated/num-core` into the unpacked folder is only for this test. The other crates keep their tests with `--workspace --exclude "$LIB_CRATE"`. `.github/cross.toml` has one table for each target of the matrix, and `runner = "native"` for s390x and powerpc64le.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-ht-conv`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.
