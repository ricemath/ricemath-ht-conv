package htconv

import (
	"bufio"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// referencePropagate maps each reference-table function to its Propagate form.
// The four functions that take a variant argument are not in the table by plain name.
var referencePropagate = map[string]func(v, s []float64, c [][]float64) (Uncertain[float64], error){
	"concentric_cylinders_conductivity_ratio":      ConcentricCylindersConductivityRatioPropagate[float64],
	"concentric_spheres_conductivity_ratio":        ConcentricSpheresConductivityRatioPropagate[float64],
	"churchill_bernstein_cylinder_nusselt":         ChurchillBernsteinCylinderNusseltPropagate[float64],
	"zukauskas_cylinder_nusselt":                   ZukauskasCylinderNusseltPropagate[float64],
	"whitaker_sphere_nusselt":                      WhitakerSphereNusseltPropagate[float64],
	"fand_cylinder_nusselt":                        FandCylinderNusseltPropagate[float64],
	"perkins_leppert_cylinder_nusselt":             PerkinsLeppertCylinderNusseltPropagate[float64],
	"sanitjai_goldstein_cylinder_nusselt":          SanitjaiGoldsteinCylinderNusseltPropagate[float64],
	"hollands_horizontal_enclosure_nusselt":        HollandsHorizontalEnclosureNusseltPropagate[float64],
	"globe_dropkin_horizontal_enclosure_nusselt":   GlobeDropkinHorizontalEnclosureNusseltPropagate[float64],
	"catton_vertical_enclosure_nusselt":            CattonVerticalEnclosureNusseltPropagate[float64],
	"macgregor_emery_vertical_enclosure_nusselt":   MacgregorEmeryVerticalEnclosureNusseltPropagate[float64],
	"straight_fin_efficiency_adiabatic_tip":        StraightFinEfficiencyAdiabaticTipPropagate[float64],
	"straight_fin_efficiency_convective_tip":       StraightFinEfficiencyConvectiveTipPropagate[float64],
	"pin_fin_efficiency_adiabatic_tip":             PinFinEfficiencyAdiabaticTipPropagate[float64],
	"pin_fin_efficiency_convective_tip":            PinFinEfficiencyConvectiveTipPropagate[float64],
	"corrected_fin_length":                         CorrectedFinLengthPropagate[float64],
	"overall_surface_efficiency":                   OverallSurfaceEfficiencyPropagate[float64],
	"annular_fin_efficiency_adiabatic_tip":         AnnularFinEfficiencyAdiabaticTipPropagate[float64],
	"annular_fin_efficiency_convective_tip":        AnnularFinEfficiencyConvectiveTipPropagate[float64],
	"flat_plate_laminar_local_nusselt":             FlatPlateLaminarLocalNusseltPropagate[float64],
	"flat_plate_laminar_average_nusselt":           FlatPlateLaminarAverageNusseltPropagate[float64],
	"flat_plate_turbulent_local_nusselt":           FlatPlateTurbulentLocalNusseltPropagate[float64],
	"flat_plate_mixed_average_nusselt":             FlatPlateMixedAverageNusseltPropagate[float64],
	"churchill_ozoe_flat_plate_local_nusselt":      ChurchillOzoeFlatPlateLocalNusseltPropagate[float64],
	"flat_plate_laminar_heat_flux_local_nusselt":   FlatPlateLaminarHeatFluxLocalNusseltPropagate[float64],
	"flat_plate_turbulent_heat_flux_local_nusselt": FlatPlateTurbulentHeatFluxLocalNusseltPropagate[float64],
	"churchill_ozoe_heat_flux_local_nusselt":       ChurchillOzoeHeatFluxLocalNusseltPropagate[float64],
	"unheated_start_laminar_factor":                UnheatedStartLaminarFactorPropagate[float64],
	"unheated_start_turbulent_factor":              UnheatedStartTurbulentFactorPropagate[float64],
	"horizontal_plate_upper_hot_nusselt":           HorizontalPlateUpperHotNusseltPropagate[float64],
	"horizontal_plate_lower_hot_nusselt":           HorizontalPlateLowerHotNusseltPropagate[float64],
	"sieder_tate_turbulent_nusselt":                SiederTateTurbulentNusseltPropagate[float64],
	"colburn_nusselt":                              ColburnNusseltPropagate[float64],
	"petukhov_nusselt":                             PetukhovNusseltPropagate[float64],
	"seban_shimazaki_nusselt":                      SebanShimazakiNusseltPropagate[float64],
	"skupinski_nusselt":                            SkupinskiNusseltPropagate[float64],
	"lyon_nusselt":                                 LyonNusseltPropagate[float64],
	"hausen_nusselt":                               HausenNusseltPropagate[float64],
	"sieder_tate_laminar_nusselt":                  SiederTateLaminarNusseltPropagate[float64],
	"vdi_laminar_mean_nusselt_t":                   VdiLaminarMeanNusseltTPropagate[float64],
	"shah_entry_mean_nusselt_t":                    ShahEntryMeanNusseltTPropagate[float64],
	"shah_london_rectangular_nusselt_t":            ShahLondonRectangularNusseltTPropagate[float64],
	"shah_london_rectangular_nusselt_h1":           ShahLondonRectangularNusseltH1Propagate[float64],
	"rectangular_hydraulic_diameter":               RectangularHydraulicDiameterPropagate[float64],
	"gnielinski_nusselt":                           GnielinskiNusseltPropagate[float64],
	"petukhov_friction_factor":                     PetukhovFrictionFactorPropagate[float64],
	"haaland_friction_factor":                      HaalandFrictionFactorPropagate[float64],
	"swamee_jain_friction_factor":                  SwameeJainFrictionFactorPropagate[float64],
	"colebrook_friction_factor":                    ColebrookFrictionFactorPropagate[float64],
	"churchill_chu_vertical_plate_nusselt":         ChurchillChuVerticalPlateNusseltPropagate[float64],
	"churchill_chu_vertical_plate_laminar_nusselt": ChurchillChuVerticalPlateLaminarNusseltPropagate[float64],
	"churchill_chu_horizontal_cylinder_nusselt":    ChurchillChuHorizontalCylinderNusseltPropagate[float64],
	"churchill_sphere_natural_nusselt":             ChurchillSphereNaturalNusseltPropagate[float64],
	"richardson_number":                            RichardsonNumberPropagate[float64],
	"popiel_churchill_vertical_cylinder_nusselt":   PopielChurchillVerticalCylinderNusseltPropagate[float64],
	"kuehn_goldstein_horizontal_cylinder_nusselt":  KuehnGoldsteinHorizontalCylinderNusseltPropagate[float64],
}

// Given the reference table of partial derivatives (tools/oracle/uncertain_reference.py),
// when one input at a time carries a standard deviation, then the propagated standard
// deviation equals |gradient| times that standard deviation for every function and point.
func TestReferenceGradientsPerInput(t *testing.T) {
	f, err := os.Open(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if cerr := f.Close(); cerr != nil {
			t.Error(cerr)
		}
	}()
	sc := bufio.NewScanner(f)
	sc.Scan()
	sc.Scan()
	seen := map[string]bool{}
	for sc.Scan() {
		cols := strings.Split(sc.Text(), "\t")
		prop, ok := referencePropagate[cols[0]]
		if !ok {
			continue
		}
		seen[cols[0]] = true
		x := parseList(t, cols[1])
		g := parseList(t, cols[3])
		for i := range x {
			s := make([]float64, len(x))
			s[i] = 0.01 * math.Abs(x[i])
			if s[i] == 0 {
				s[i] = 1e-3
			}
			u, err := prop(x, s, nil)
			if err != nil {
				t.Errorf("%s %v: %v", cols[0], x, err)
				continue
			}
			want := math.Abs(g[i]) * s[i]
			if u.Err != nil {
				t.Logf("%s %v input %d unavailable: %v", cols[0], x, i, u.Err)
				continue
			}
			if math.Abs(u.StdDev-want) > 1e-6*math.Abs(want)+1e-9*math.Abs(u.Value) {
				t.Errorf("%s %v input %d: sd %v want %v", cols[0], x, i, u.StdDev, want)
			}
		}
	}
	if len(seen) != len(referencePropagate) {
		t.Errorf("table covers %d of %d functions", len(seen), len(referencePropagate))
	}
}

// Given the reference table, when each row is propagated with exact inputs and with a
// 1e-4 relative standard deviation, then the value and gradient agree with the table, the
// exact standard deviation is zero and the two values are bit-equal.
func TestReferenceValueGradientReplay(t *testing.T) {
	f, err := os.Open(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if cerr := f.Close(); cerr != nil {
			t.Error(cerr)
		}
	}()
	sc := bufio.NewScanner(f)
	sc.Scan()
	sc.Scan()
	rows := 0
	for sc.Scan() {
		cols := strings.Split(sc.Text(), "\t")
		prop, ok := referencePropagate[cols[0]]
		if !ok {
			continue
		}
		x := parseList(t, cols[1])
		want := parseList(t, cols[2])[0]
		grad := parseList(t, cols[3])
		exact, err := prop(x, make([]float64, len(x)), nil)
		if err != nil {
			t.Errorf("%s %v: %v", cols[0], x, err)
			continue
		}
		sd := make([]float64, len(x))
		for i := range x {
			sd[i] = 1e-4 * x[i]
		}
		with, err := prop(x, sd, nil)
		if err != nil {
			t.Errorf("%s %v: %v", cols[0], x, err)
			continue
		}
		rows++
		if exact.StdDev != 0 {
			t.Errorf("%s %v: exact sd %v", cols[0], x, exact.StdDev)
		}
		if math.Float64bits(exact.Value) != math.Float64bits(with.Value) {
			t.Errorf("%s %v: value bits differ", cols[0], x)
		}
		if math.Abs(exact.Value/want-1) > 1e-9 {
			t.Errorf("%s %v: value %v want %v", cols[0], x, exact.Value, want)
		}
		checkGradient(t, cols[0], exact.Gradient, grad)
	}
	if rows == 0 {
		t.Error("no rows replayed")
	}
}

func checkGradient(t *testing.T, name string, got, want []float64) {
	t.Helper()
	if len(got) != len(want) {
		t.Errorf("%s: gradient length %d want %d", name, len(got), len(want))
		return
	}
	for i, g := range want {
		if math.Abs(got[i]-g) > 1e-9*math.Max(math.Abs(g), 1e-300) {
			t.Errorf("%s: gradient %d %v want %v", name, i, got[i], g)
		}
	}
}

func parseList(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, p := range parts {
		v, err := strconv.ParseFloat(strings.TrimSpace(p), 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}
