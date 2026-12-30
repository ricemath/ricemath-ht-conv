step "basics: files, versions, workflows, links, words, package (standard-library check with self-test)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "parts list and pkg-config file of the C library"
basics_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-ht-conv-capi "$basics_dir/capi.cdx.json"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$basics_dir/capi.cdx.json"
mkdir -p "$basics_dir/pkg/include" "$basics_dir/pkg/lib"
cp capi/include/*.h "$basics_dir/pkg/include/"
cp target/release/libricemath_ht_conv_capi.so "$basics_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_dir/pkg" ricemath_ht_conv_capi
PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig" pkg-config --exists ricemath_ht_conv_capi
# shellcheck disable=SC2046
cc -std=c99 -o "$basics_dir/example" capi/examples/example.c \
  $(PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_ht_conv_capi)
LD_LIBRARY_PATH="$basics_dir/pkg/lib" "$basics_dir/example" >/dev/null
