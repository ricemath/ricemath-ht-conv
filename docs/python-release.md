# Releasing the pyrmathhtconv Python package

The package is published to PyPI by the `publish` job of `.github/workflows/wheels.yml`. The job
runs only when a tag `py-v<version>` is pushed. It uses PyPI trusted publishing (OIDC): there is no
API token and no secret in the repository.

## Release steps

1. Bump `version` in `python/pyproject.toml` (for example `0.1.1`).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main` (for example `py-v0.1.1`).
4. The workflow builds the wheels for each platform, checks that the version of
   `python/pyproject.toml` equals the tag, and publishes the wheels to PyPI.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).
The Rust tag `v*` does not start this workflow.
The gate fails when a workflow file names a macOS runner that GitHub retired.

## Trusted publisher (set up once, before the first tag)

On PyPI, add a trusted publisher to the project `pyrmathhtconv` with these fields:

| Field | Value |
| --- | --- |
| PyPI project | `pyrmathhtconv` |
| Owner | `ricemath` |
| Repository | `ricemath-ht-conv` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

The GitHub environment `pypi` must exist in the repository. The publish job names it, and its
URL is `https://pypi.org/p/pyrmathhtconv`.
