package htconv

import (
	"testing"

	"github.com/ricemath/ricemath-ht-conv-rust/go/internal/fixture"
)

// Given enum values, when formatted, then known variants have fixture spellings.
func TestHeatFlowAndTubeLayoutStrings(t *testing.T) {
	if HeatFlowToFluid.String() != "to_fluid" || HeatFlowFromFluid.String() != "from_fluid" {
		t.Fatal("heat flow spellings")
	}
	if TubeLayoutAligned.String() != "aligned" || TubeLayoutStaggered.String() != "staggered" {
		t.Fatal("tube layout spellings")
	}
	if HeatFlow(-1).String() != "HeatFlow(-1)" || TubeLayout(99).String() != "TubeLayout(99)" {
		t.Fatal("unknown enum values must retain their integer")
	}
}

// Given fixture variants, when compared to enums, then every direction and layout is represented.
func TestHeatFlowTubeLayoutFixtureReplay(t *testing.T) {
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read("testdata/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		counts := map[string]int{
			HeatFlowToFluid.String(): 0, HeatFlowFromFluid.String(): 0,
			TubeLayoutAligned.String(): 0, TubeLayoutStaggered.String(): 0,
		}
		for _, row := range table.Rows {
			variant := row[table.Col("variant")]
			if _, ok := counts[variant]; ok {
				counts[variant]++
			}
		}
		for variant, count := range counts {
			if count == 0 {
				t.Fatalf("%s: variant %q missing", name, variant)
			}
		}
		t.Logf("%s: enum variant replay: %v", name, counts)
	}
}
