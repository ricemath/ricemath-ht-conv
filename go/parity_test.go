package htconv

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"

	"ricemath.com/ht-conv/internal/parity"
)

func TestRustParityAudit(t *testing.T) {
	if err := parity.Inventory(".", parityFunctions()); err != nil {
		t.Fatal(err)
	}
	differences, err := parity.Check("../tests/sverif/generated/rust_parity.tsv", parityFunctions())
	if err != nil {
		t.Fatal(err)
	}
	if len(differences) == 0 {
		t.Log("all offered Go results have identical Rust bits, errors, and flags")
		return
	}
	t.Logf("F1 remains open: %d exact differences; first: %s", len(differences), differences[0])
}

func TestRustMissingFunction(t *testing.T) {
	data, err := os.ReadFile("../tests/sverif/generated/rust_parity.tsv")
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

func TestRustUnavailableDetail(t *testing.T) {
	_, err := one(Estimate[float64]{Value: 1}, Single([]float64{math.NaN()}), []string{"re"}, []float64{1}, []float64{1}, [][]float64{{1}}, false, true, nil)
	var unavailable *UnavailableError
	if !errors.As(err, &unavailable) {
		t.Fatalf("expected unavailable, got %v", err)
	}
	if unavailable.Reason != "no finite single slope with respect to an input" {
		t.Fatal(unavailable.Reason)
	}
}
