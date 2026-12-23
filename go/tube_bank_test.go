package htconv

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

func tubeBankLayout(t *testing.T, variant string) TubeLayout {
	t.Helper()
	layout, ok := map[string]TubeLayout{"aligned": TubeLayoutAligned, "staggered": TubeLayoutStaggered}[variant]
	if !ok {
		t.Fatalf("unknown layout %q", variant)
	}
	return layout
}

// Given either float width, when the three fixtures replay, then values, flags and errors match Rust.
func TestZukauskasTubeBankNusseltReplayF64(t *testing.T) { replayTubeBank[float64](t) }
func TestZukauskasTubeBankNusseltReplayF32(t *testing.T) { replayTubeBank[float32](t) }

func replayTubeBank[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		name                string
		call                func(string, []T) (Estimate[T], error)
		rows, errors, flags int
	}{
		{"zukauskas_tube_bank_nusselt", func(v string, a []T) (Estimate[T], error) {
			return ZukauskasTubeBankNusselt(tubeBankLayout(t, v), a[0], a[1], a[2], a[3])
		}, 484, 16, 248},
		{"zukauskas_row_correction", func(v string, _ []T) (Estimate[T], error) {
			layout, count, ok := strings.Cut(v, "/")
			if !ok {
				t.Fatalf("missing row count: %q", v)
			}
			rows, err := strconv.ParseUint(count, 10, 32)
			if err != nil {
				t.Fatal(err)
			}
			return ZukauskasRowCorrection[T](tubeBankLayout(t, layout), uint32(rows))
		}, 52, 2, 0},
		{"tube_bank_max_velocity_ratio", func(v string, a []T) (Estimate[T], error) {
			return TubeBankMaxVelocityRatio(tubeBankLayout(t, v), a[0], a[1])
		}, 92, 13, 0},
	}
	for _, c := range cases {
		r := replay(t, c.name, c.call)
		t.Logf("%s report: %+v", c.name, r)
		if r.rows != c.rows || r.errorRows != c.errors || r.flaggedRows != c.flags || r.xRows != 0 {
			t.Errorf("%s: unexpected counts %+v", c.name, r)
		}
	}
}

// Given row counts, when corrected, then the table ends match and factors never fall.
func TestZukauskasRowCorrectionEndsAndTableEnds(t *testing.T) {
	for layout, want := range map[TubeLayout]float64{TubeLayoutAligned: 0.70, TubeLayoutStaggered: 0.64} {
		first, err := ZukauskasRowCorrection[float64](layout, 1)
		if err != nil || math.Abs(first.Value-want) > 1e-15 {
			t.Fatalf("first: %+v, %v", first, err)
		}
		for _, rows := range []uint32{20, 21, 25, 30, 100, math.MaxUint32} {
			got, err := ZukauskasRowCorrection[float64](layout, rows)
			if err != nil || got.Value != 1 || !got.InRange() {
				t.Errorf("%v rows=%d: %+v, %v", layout, rows, got, err)
			}
		}
	}
}

func TestZukauskasRowCorrectionDoesNotFall(t *testing.T) {
	for _, layout := range []TubeLayout{TubeLayoutAligned, TubeLayoutStaggered} {
		previous := 0.0
		for rows := uint32(1); rows <= 30; rows++ {
			got, err := ZukauskasRowCorrection[float64](layout, rows)
			if err != nil || got.Value < previous {
				t.Fatalf("%v rows=%d: %+v after %g, %v", layout, rows, got, previous, err)
			}
			previous = got.Value
		}
	}
}

// Given aligned pitch two, when computing Vmax/V, then it is two.
func TestTubeBankMaxVelocityRatioAlignedAtPitchTwo(t *testing.T) {
	got, err := TubeBankMaxVelocityRatio(TubeLayoutAligned, 2.0, 2.0)
	if err != nil || got.Value != 2 {
		t.Fatalf("%+v, %v", got, err)
	}
}

// Given equal bulk and wall Pr, when Pr increases eightfold, then Nu scales as Pr^0.36.
func TestZukauskasTubeBankNusseltScalesAsPrandtlToThe036(t *testing.T) {
	low, err := ZukauskasTubeBankNusselt(TubeLayoutAligned, 1e4, 1.0, 1.0, 1.0)
	if err != nil {
		t.Fatal(err)
	}
	high, err := ZukauskasTubeBankNusselt(TubeLayoutAligned, 1e4, 8.0, 8.0, 1.0)
	if err != nil {
		t.Fatal(err)
	}
	want := math.Pow(8, 0.36)
	if math.Abs(high.Value/low.Value-want) > 1e-12*want {
		t.Fatalf("%g / %g, want %g", high.Value, low.Value, want)
	}
}

func TestZukauskasRowCorrectionZeroRowsIsInvalid(t *testing.T) {
	for _, layout := range []TubeLayout{TubeLayoutAligned, TubeLayoutStaggered} {
		_, err := ZukauskasRowCorrection[float64](layout, 0)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "rows" || invalid.Reason != "must be at least 1" {
			t.Fatalf("%v", err)
		}
	}
}

func tubeBankAgrees(t *testing.T, narrow Estimate[float32], wide Estimate[float64]) {
	t.Helper()
	if math.Abs(float64(narrow.Value)-wide.Value) > 32*float64(epsilon[float32]())*math.Abs(wide.Value) {
		t.Errorf("%+v vs %+v", narrow, wide)
	}
}

func tubeBankMust[T Float](t *testing.T, got Estimate[T], err error) Estimate[T] {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return got
}

// Given representative geometries, when evaluated at both widths, then f32 agrees with f64.
func TestZukauskasTubeBankNusseltF32AgreesWithF64(t *testing.T) {
	for _, c := range []struct {
		layout              TubeLayout
		re, pr, wall, pitch float32
	}{
		{TubeLayoutAligned, 1e4, 0.7, 0.7, 1}, {TubeLayoutStaggered, 1e4, 7, 5, 1.2},
	} {
		n, ne := ZukauskasTubeBankNusselt(c.layout, c.re, c.pr, c.wall, c.pitch)
		w, we := ZukauskasTubeBankNusselt(c.layout, float64(c.re), float64(c.pr), float64(c.wall), float64(c.pitch))
		tubeBankAgrees(t, tubeBankMust(t, n, ne), tubeBankMust(t, w, we))
	}
	for _, c := range []struct {
		layout TubeLayout
		rows   uint32
	}{{TubeLayoutAligned, 4}, {TubeLayoutStaggered, 6}} {
		n, ne := ZukauskasRowCorrection[float32](c.layout, c.rows)
		w, we := ZukauskasRowCorrection[float64](c.layout, c.rows)
		tubeBankAgrees(t, tubeBankMust(t, n, ne), tubeBankMust(t, w, we))
	}
	for _, c := range []struct {
		layout TubeLayout
		st, sl float32
	}{{TubeLayoutAligned, 2, 2}, {TubeLayoutStaggered, 1.5, 0.9}} {
		n, ne := TubeBankMaxVelocityRatio(c.layout, c.st, c.sl)
		w, we := TubeBankMaxVelocityRatio(c.layout, float64(c.st), float64(c.sl))
		tubeBankAgrees(t, tubeBankMust(t, n, ne), tubeBankMust(t, w, we))
	}
}

// Given invalid inputs, when evaluated, then errors.As identifies the first Rust input name.
func TestZukauskasTubeBankNusseltInputOrder(t *testing.T) {
	names := []string{"re", "pr", "pr_wall", "st_over_sl"}
	for i, name := range names {
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			a := [4]float64{1e4, 7, 5, 1}
			for j := i; j < len(a); j++ {
				a[j] = bad
			}
			_, err := ZukauskasTubeBankNusselt(TubeLayoutAligned, a[0], a[1], a[2], a[3])
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != name {
				t.Errorf("%s: %v", name, err)
			}
		}
	}
	_, err := ZukauskasTubeBankNusselt(TubeLayoutAligned, math.MaxFloat64, math.MaxFloat64, math.SmallestNonzeroFloat64, 1.0)
	var noValue *NoValueError
	if !errors.As(err, &noValue) {
		t.Fatalf("overflow: %v", err)
	}
}

// Given the public Rust modules, when compared with concrete Go function values, then the sets agree.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := tubeBankPublicPorts()
	found := make(map[string]bool)
	src := repoDir(t, "src")
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)[<(]`)
	for _, module := range []string{
		"annulus", "cylinder_sphere", "enclosure", "flat_plate", "horizontal_plate",
		"internal_classic", "internal_laminar", "internal_turbulent", "natural_external", "tube_bank", "fin",
	} {
		source, err := fs.ReadFile(src, module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		production, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		matches := pattern.FindAllStringSubmatch(production, -1)
		if len(matches) == 0 {
			t.Errorf("no public functions in %s", module)
		}
		for _, match := range matches {
			name := match[1]
			found[name] = true
			if port, ok := ports[name]; !ok || port == nil {
				t.Errorf("missing Go port for %s", name)
			}
		}
	}
	for name := range ports {
		if !found[name] {
			t.Errorf("Go map entry has no Rust function: %s", name)
		}
	}
	if len(found) != 62 || len(ports) != 62 {
		t.Errorf("Rust=%d Go=%d, want 62", len(found), len(ports))
	}
	checkPendingGo(t, src)
}

// pendingGo lists, by full name, each Rust `_u` and `_propagate` function that Go does not
// have yet. The Go row for uncertain numbers empties it.
func pendingGo() map[string]bool { //nolint:funlen // one literal list of full names, emptied by the Go row
	return map[string]bool{
		"annular_fin_efficiency_adiabatic_tip_propagate":         true,
		"annular_fin_efficiency_adiabatic_tip_u":                 true,
		"annular_fin_efficiency_convective_tip_propagate":        true,
		"annular_fin_efficiency_convective_tip_u":                true,
		"catton_vertical_enclosure_nusselt_propagate":            true,
		"catton_vertical_enclosure_nusselt_u":                    true,
		"churchill_bernstein_cylinder_nusselt_propagate":         true,
		"churchill_bernstein_cylinder_nusselt_u":                 true,
		"churchill_ozoe_flat_plate_local_nusselt_propagate":      true,
		"churchill_ozoe_flat_plate_local_nusselt_u":              true,
		"churchill_ozoe_heat_flux_local_nusselt_propagate":       true,
		"churchill_ozoe_heat_flux_local_nusselt_u":               true,
		"colburn_nusselt_propagate":                              true,
		"colburn_nusselt_u":                                      true,
		"concentric_cylinders_conductivity_ratio_propagate":      true,
		"concentric_cylinders_conductivity_ratio_u":              true,
		"concentric_spheres_conductivity_ratio_propagate":        true,
		"concentric_spheres_conductivity_ratio_u":                true,
		"corrected_fin_length_propagate":                         true,
		"corrected_fin_length_u":                                 true,
		"fand_cylinder_nusselt_propagate":                        true,
		"fand_cylinder_nusselt_u":                                true,
		"flat_plate_laminar_average_nusselt_propagate":           true,
		"flat_plate_laminar_average_nusselt_u":                   true,
		"flat_plate_laminar_heat_flux_local_nusselt_propagate":   true,
		"flat_plate_laminar_heat_flux_local_nusselt_u":           true,
		"flat_plate_laminar_local_nusselt_propagate":             true,
		"flat_plate_laminar_local_nusselt_u":                     true,
		"flat_plate_mixed_average_nusselt_propagate":             true,
		"flat_plate_mixed_average_nusselt_u":                     true,
		"flat_plate_turbulent_heat_flux_local_nusselt_propagate": true,
		"flat_plate_turbulent_heat_flux_local_nusselt_u":         true,
		"flat_plate_turbulent_local_nusselt_propagate":           true,
		"flat_plate_turbulent_local_nusselt_u":                   true,
		"globe_dropkin_horizontal_enclosure_nusselt_propagate":   true,
		"globe_dropkin_horizontal_enclosure_nusselt_u":           true,
		"gnielinski_nusselt_propagate":                           true,
		"gnielinski_nusselt_u":                                   true,
		"hausen_nusselt_propagate":                               true,
		"hausen_nusselt_u":                                       true,
		"hollands_horizontal_enclosure_nusselt_propagate":        true,
		"hollands_horizontal_enclosure_nusselt_u":                true,
		"horizontal_plate_lower_hot_nusselt_propagate":           true,
		"horizontal_plate_lower_hot_nusselt_u":                   true,
		"horizontal_plate_upper_hot_nusselt_propagate":           true,
		"horizontal_plate_upper_hot_nusselt_u":                   true,
		"lyon_nusselt_propagate":                                 true,
		"lyon_nusselt_u":                                         true,
		"macgregor_emery_vertical_enclosure_nusselt_propagate":   true,
		"macgregor_emery_vertical_enclosure_nusselt_u":           true,
		"overall_surface_efficiency_propagate":                   true,
		"overall_surface_efficiency_u":                           true,
		"perkins_leppert_cylinder_nusselt_propagate":             true,
		"perkins_leppert_cylinder_nusselt_u":                     true,
		"petukhov_friction_factor_propagate":                     true,
		"petukhov_friction_factor_u":                             true,
		"petukhov_nusselt_propagate":                             true,
		"petukhov_nusselt_u":                                     true,
		"pin_fin_efficiency_adiabatic_tip_propagate":             true,
		"pin_fin_efficiency_adiabatic_tip_u":                     true,
		"pin_fin_efficiency_convective_tip_propagate":            true,
		"pin_fin_efficiency_convective_tip_u":                    true,
		"rectangular_hydraulic_diameter_propagate":               true,
		"rectangular_hydraulic_diameter_u":                       true,
		"sanitjai_goldstein_cylinder_nusselt_propagate":          true,
		"sanitjai_goldstein_cylinder_nusselt_u":                  true,
		"seban_shimazaki_nusselt_propagate":                      true,
		"seban_shimazaki_nusselt_u":                              true,
		"shah_entry_mean_nusselt_t_propagate":                    true,
		"shah_entry_mean_nusselt_t_u":                            true,
		"shah_london_rectangular_nusselt_h1_propagate":           true,
		"shah_london_rectangular_nusselt_h1_u":                   true,
		"shah_london_rectangular_nusselt_t_propagate":            true,
		"shah_london_rectangular_nusselt_t_u":                    true,
		"sieder_tate_laminar_nusselt_propagate":                  true,
		"sieder_tate_laminar_nusselt_u":                          true,
		"sieder_tate_turbulent_nusselt_propagate":                true,
		"sieder_tate_turbulent_nusselt_u":                        true,
		"skupinski_nusselt_propagate":                            true,
		"skupinski_nusselt_u":                                    true,
		"straight_fin_efficiency_adiabatic_tip_propagate":        true,
		"straight_fin_efficiency_adiabatic_tip_u":                true,
		"straight_fin_efficiency_convective_tip_propagate":       true,
		"straight_fin_efficiency_convective_tip_u":               true,
		"unheated_start_laminar_factor_propagate":                true,
		"unheated_start_laminar_factor_u":                        true,
		"unheated_start_turbulent_factor_propagate":              true,
		"unheated_start_turbulent_factor_u":                      true,
		"vdi_laminar_mean_nusselt_t_propagate":                   true,
		"vdi_laminar_mean_nusselt_t_u":                           true,
		"whitaker_sphere_nusselt_propagate":                      true,
		"whitaker_sphere_nusselt_u":                              true,
		"zukauskas_cylinder_nusselt_propagate":                   true,
		"zukauskas_cylinder_nusselt_u":                           true,
		"dittus_boelter_nusselt_propagate":                       true,
		"dittus_boelter_nusselt_u":                               true,
		"haaland_friction_factor_propagate":                      true,
		"haaland_friction_factor_u":                              true,
		"swamee_jain_friction_factor_propagate":                  true,
		"swamee_jain_friction_factor_u":                          true,
		"colebrook_friction_factor_propagate":                    true,
		"colebrook_friction_factor_u":                            true,
		"churchill_chu_vertical_plate_nusselt_propagate":         true,
		"churchill_chu_vertical_plate_nusselt_u":                 true,
		"churchill_chu_vertical_plate_laminar_nusselt_propagate": true,
		"churchill_chu_vertical_plate_laminar_nusselt_u":         true,
		"churchill_chu_horizontal_cylinder_nusselt_propagate":    true,
		"churchill_chu_horizontal_cylinder_nusselt_u":            true,
		"churchill_sphere_natural_nusselt_propagate":             true,
		"churchill_sphere_natural_nusselt_u":                     true,
		"mixed_convection_nusselt_propagate":                     true,
		"mixed_convection_nusselt_u":                             true,
		"richardson_number_propagate":                            true,
		"richardson_number_u":                                    true,
		"popiel_churchill_vertical_cylinder_nusselt_propagate":   true,
		"popiel_churchill_vertical_cylinder_nusselt_u":           true,
		"kuehn_goldstein_horizontal_cylinder_nusselt_propagate":  true,
		"kuehn_goldstein_horizontal_cylinder_nusselt_u":          true,
		"zukauskas_tube_bank_nusselt_propagate":                  true,
		"zukauskas_tube_bank_nusselt_u":                          true,
		"tube_bank_max_velocity_ratio_propagate":                 true,
		"tube_bank_max_velocity_ratio_u":                         true,
	}
}

// Given the Rust modules, when the functions made by the `uncertain_smooth!` and
// `uncertain_fn!` macros are listed, then each is in pendingGo or has a Go function, and
// pendingGo names only a Rust function that Go still lacks.
func checkPendingGo(t *testing.T, src fs.FS) {
	t.Helper()
	pending := pendingGo()
	pattern := regexp.MustCompile(`(?m)^uncertain_(?:smooth|fn)!\(\s*([a-z0-9_]+),\s*([a-z0-9_]+),`)
	explicit := regexp.MustCompile(`(?m)^[a-z_]+_forms!\(\s*([a-z0-9_]+),\s*([a-z0-9_]+),?\s*\);`)
	generated := make(map[string]bool)
	entries, err := fs.ReadDir(src, ".")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		if !strings.HasSuffix(entry.Name(), ".rs") || entry.Name() == "uncertain.rs" {
			continue
		}
		source, err := fs.ReadFile(src, entry.Name())
		if err != nil {
			t.Fatal(err)
		}
		production, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(production, -1) {
			generated[match[1]] = true
			generated[match[2]] = true
		}
		for _, match := range explicit.FindAllStringSubmatch(production, -1) {
			generated[match[1]] = true
			generated[match[2]] = true
		}
	}
	for name := range generated {
		if !pending[name] && tubeBankPublicPorts()[name] == nil {
			t.Errorf("missing Go port for %s (add it to pendingGo only for the Go row to take out)", name)
		}
	}
	for name := range pending {
		if !generated[name] {
			t.Errorf("pendingGo has no Rust function: %s", name)
		}
		if tubeBankPublicPorts()[name] != nil || goHasFunction(t, name) {
			t.Errorf("pendingGo names a function that Go has: %s", name)
		}
	}
}

func tubeBankPublicPorts() map[string]any {
	return map[string]any{
		"concentric_cylinders_conductivity_ratio":      ConcentricCylindersConductivityRatio[float64],
		"concentric_spheres_conductivity_ratio":        ConcentricSpheresConductivityRatio[float64],
		"churchill_bernstein_cylinder_nusselt":         ChurchillBernsteinCylinderNusselt[float64],
		"zukauskas_cylinder_nusselt":                   ZukauskasCylinderNusselt[float64],
		"whitaker_sphere_nusselt":                      WhitakerSphereNusselt[float64],
		"fand_cylinder_nusselt":                        FandCylinderNusselt[float64],
		"perkins_leppert_cylinder_nusselt":             PerkinsLeppertCylinderNusselt[float64],
		"sanitjai_goldstein_cylinder_nusselt":          SanitjaiGoldsteinCylinderNusselt[float64],
		"hollands_horizontal_enclosure_nusselt":        HollandsHorizontalEnclosureNusselt[float64],
		"globe_dropkin_horizontal_enclosure_nusselt":   GlobeDropkinHorizontalEnclosureNusselt[float64],
		"catton_vertical_enclosure_nusselt":            CattonVerticalEnclosureNusselt[float64],
		"macgregor_emery_vertical_enclosure_nusselt":   MacgregorEmeryVerticalEnclosureNusselt[float64],
		"flat_plate_laminar_local_nusselt":             FlatPlateLaminarLocalNusselt[float64],
		"flat_plate_laminar_average_nusselt":           FlatPlateLaminarAverageNusselt[float64],
		"flat_plate_turbulent_local_nusselt":           FlatPlateTurbulentLocalNusselt[float64],
		"flat_plate_mixed_average_nusselt":             FlatPlateMixedAverageNusselt[float64],
		"churchill_ozoe_flat_plate_local_nusselt":      ChurchillOzoeFlatPlateLocalNusselt[float64],
		"flat_plate_laminar_heat_flux_local_nusselt":   FlatPlateLaminarHeatFluxLocalNusselt[float64],
		"flat_plate_turbulent_heat_flux_local_nusselt": FlatPlateTurbulentHeatFluxLocalNusselt[float64],
		"churchill_ozoe_heat_flux_local_nusselt":       ChurchillOzoeHeatFluxLocalNusselt[float64],
		"unheated_start_laminar_factor":                UnheatedStartLaminarFactor[float64],
		"unheated_start_turbulent_factor":              UnheatedStartTurbulentFactor[float64],
		"horizontal_plate_upper_hot_nusselt":           HorizontalPlateUpperHotNusselt[float64],
		"horizontal_plate_lower_hot_nusselt":           HorizontalPlateLowerHotNusselt[float64],
		"sieder_tate_turbulent_nusselt":                SiederTateTurbulentNusselt[float64],
		"colburn_nusselt":                              ColburnNusselt[float64],
		"petukhov_nusselt":                             PetukhovNusselt[float64],
		"seban_shimazaki_nusselt":                      SebanShimazakiNusselt[float64],
		"skupinski_nusselt":                            SkupinskiNusselt[float64],
		"lyon_nusselt":                                 LyonNusselt[float64],
		"hausen_nusselt":                               HausenNusselt[float64],
		"sieder_tate_laminar_nusselt":                  SiederTateLaminarNusselt[float64],
		"vdi_laminar_mean_nusselt_t":                   VdiLaminarMeanNusseltT[float64],
		"shah_entry_mean_nusselt_t":                    ShahEntryMeanNusseltT[float64],
		"shah_london_rectangular_nusselt_t":            ShahLondonRectangularNusseltT[float64],
		"shah_london_rectangular_nusselt_h1":           ShahLondonRectangularNusseltH1[float64],
		"rectangular_hydraulic_diameter":               RectangularHydraulicDiameter[float64],
		"dittus_boelter_nusselt":                       DittusBoelterNusselt[float64],
		"gnielinski_nusselt":                           GnielinskiNusselt[float64],
		"petukhov_friction_factor":                     PetukhovFrictionFactor[float64],
		"haaland_friction_factor":                      HaalandFrictionFactor[float64],
		"swamee_jain_friction_factor":                  SwameeJainFrictionFactor[float64],
		"colebrook_friction_factor":                    ColebrookFrictionFactor[float64],
		"churchill_chu_vertical_plate_nusselt":         ChurchillChuVerticalPlateNusselt[float64],
		"churchill_chu_vertical_plate_laminar_nusselt": ChurchillChuVerticalPlateLaminarNusselt[float64],
		"churchill_chu_horizontal_cylinder_nusselt":    ChurchillChuHorizontalCylinderNusselt[float64],
		"churchill_sphere_natural_nusselt":             ChurchillSphereNaturalNusselt[float64],
		"mixed_convection_nusselt":                     MixedConvectionNusselt[float64],
		"richardson_number":                            RichardsonNumber[float64],
		"popiel_churchill_vertical_cylinder_nusselt":   PopielChurchillVerticalCylinderNusselt[float64],
		"kuehn_goldstein_horizontal_cylinder_nusselt":  KuehnGoldsteinHorizontalCylinderNusselt[float64],
		"zukauskas_tube_bank_nusselt":                  ZukauskasTubeBankNusselt[float64],
		"zukauskas_row_correction":                     ZukauskasRowCorrection[float64],
		"tube_bank_max_velocity_ratio":                 TubeBankMaxVelocityRatio[float64],
		"straight_fin_efficiency_adiabatic_tip":        StraightFinEfficiencyAdiabaticTip[float64],
		"straight_fin_efficiency_convective_tip":       StraightFinEfficiencyConvectiveTip[float64],
		"pin_fin_efficiency_adiabatic_tip":             PinFinEfficiencyAdiabaticTip[float64],
		"pin_fin_efficiency_convective_tip":            PinFinEfficiencyConvectiveTip[float64],
		"corrected_fin_length":                         CorrectedFinLength[float64],
		"overall_surface_efficiency":                   OverallSurfaceEfficiency[float64],
		"annular_fin_efficiency_adiabatic_tip":         AnnularFinEfficiencyAdiabaticTip[float64],
		"annular_fin_efficiency_convective_tip":        AnnularFinEfficiencyConvectiveTip[float64],
	}
}

// goHasFunction reports whether a Go source file of the package declares the exported
// function that matches the Rust name (snake case to camel case).
func goHasFunction(t *testing.T, rustName string) bool {
	t.Helper()
	var camel strings.Builder
	for _, part := range strings.Split(rustName, "_") {
		camel.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	declaration := regexp.MustCompile(`(?m)^func ` + camel.String() + `[\[(]`)
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		source, err := fs.ReadFile(os.DirFS("."), file)
		if err != nil {
			t.Fatal(err)
		}
		if declaration.Match(source) {
			return true
		}
	}
	return false
}
