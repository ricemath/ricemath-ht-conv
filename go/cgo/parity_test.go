//go:build cgo && ricemath_capi

package htconvcgo

import (
	"os"
	"strings"
	"testing"

	"ricemath.com/ht-conv/internal/parity"
)

func TestRustExactParity(t *testing.T) {
	if err := parity.Inventory(".", parityFunctions()); err != nil {
		t.Fatal(err)
	}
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
	file, err := os.CreateTemp(t.TempDir(), "removed-*.tsv")
	if err != nil {
		t.Fatal(err)
	}
	path := file.Name()
	_, writeErr := file.WriteString(strings.Join(kept, "\n"))
	closeErr := file.Close()
	if writeErr != nil {
		t.Fatal(writeErr)
	}
	if closeErr != nil {
		t.Fatal(closeErr)
	}
	_, err = parity.Check(path, parityFunctions())
	if err == nil || !strings.Contains(err.Error(), "dittus_boelter_nusselt") {
		t.Fatalf("missing function was not named: %v", err)
	}
}
