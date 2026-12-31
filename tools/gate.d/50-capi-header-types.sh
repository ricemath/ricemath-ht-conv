step "C library: typed header check (pointers, struct layout, constants, version)"
python3 -I tools/sverif/header_ptrs.py --check
python3 -I tools/sverif/header_ptrs.py --list capi/tests/header_ptrs.inc
core_version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cc -std=c11 -Wall -Wextra -Werror -pedantic -DEXPECT_VERSION="\"$core_version\"" -I capi/include capi/tests/header_types.c target/release/libricemath_ht_conv_capi.a -ldl -lpthread -lm -o target/capi/header_types
target/capi/header_types
