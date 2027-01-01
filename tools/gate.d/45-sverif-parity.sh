step "sverif: C and cgo exact Rust-result corpus and missing-function checks"
python3 -I tools/sverif/check_parity.py
nice -n 10 go test -C go -p 2 -tags ricemath_capi -run 'TestRust' -count=1 ./cgo
