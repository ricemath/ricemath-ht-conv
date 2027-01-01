//go:build cgo && ricemath_capi

package htconvcgo

import (
 "testing"
 "ricemath.com/ht-conv/internal/parity"
)

func TestRustExactParity(t *testing.T) {
 differences,err:=parity.Check("../../tests/sverif/generated/rust_parity.tsv",parityFunctions())
 if err!=nil {t.Fatal(err)}
 for _,difference:=range differences {t.Error(difference)}
}
