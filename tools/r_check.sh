#!/usr/bin/env bash
# Install the R package under target/ and run its testthat files. Offline; one purpose.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
export RICEMATH_HT_CONV_ROOT="$here"
cd "$here"
cargo build --offline --locked --release -p ricemath-ht-conv-capi
mkdir -p target/r-lib target/r-package
cp -R r/. target/r-package/
R CMD INSTALL -l target/r-lib --no-multiarch --preclean target/r-package
filter=${1:-}
Rscript -e 'args <- commandArgs(TRUE); lib <- c("target/r-lib", .libPaths()); .libPaths(lib); testthat::test_dir("r/tests/testthat", package = "ricemath.htconv", load_package = "installed", stop_on_failure = TRUE, filter = if (nzchar(args[1])) args[1] else NULL)' "$filter"
