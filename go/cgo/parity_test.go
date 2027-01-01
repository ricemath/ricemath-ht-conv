//go:build cgo && ricemath_capi

package htconvcgo

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"ricemath.com/ht-conv/internal/parity"
)

func TestRustExactParity(t *testing.T) {
	differences, err := parity.Check("../../tests/sverif/generated/rust_parity.tsv", parityFunctions())
	if err != nil {
		t.Fatal(err)
	}
	for _, difference := range differences {
		t.Error(difference)
	}
}

func TestRustMissingFunction(t *testing.T) {
	data, err := os.ReadFile("../../tests/sverif/generated/rust_parity.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var kept []string
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.HasPrefix(line, "dittus_boelter_nusselt/") {
			kept = append(kept, line)
		}
	}
	path := filepath.Join(t.TempDir(), "removed.tsv")
	if err := os.WriteFile(path, []byte(strings.Join(kept, "\n")), 0o600); err != nil {
		t.Fatal(err)
	}
	_, err = parity.Check(path, parityFunctions())
	if err == nil || !strings.Contains(err.Error(), "dittus_boelter_nusselt") {
		t.Fatalf("missing function was not named: %v", err)
	}
}
