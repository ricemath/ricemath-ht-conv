//go:build cgo

package htconvcgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	htconv "github.com/ricemath/ricemath-ht-conv-rust/go"
	"github.com/ricemath/ricemath-ht-conv-rust/go/internal/fixture"
)

type agreementCase struct {
	name                 string
	c64, go64, c32, go32 any
}

func agreementCases() []agreementCase {
	return []agreementCase{
		{"dittus_boelter_nusselt", DittusBoelterNusselt, htconv.DittusBoelterNusselt[float64], DittusBoelterNusseltF32, htconv.DittusBoelterNusselt[float32]},
		{"gnielinski_nusselt", GnielinskiNusselt, htconv.GnielinskiNusselt[float64], GnielinskiNusseltF32, htconv.GnielinskiNusselt[float32]},
		{"petukhov_friction_factor", PetukhovFrictionFactor, htconv.PetukhovFrictionFactor[float64], PetukhovFrictionFactorF32, htconv.PetukhovFrictionFactor[float32]},
		{"sieder_tate_turbulent_nusselt", SiederTateTurbulentNusselt, htconv.SiederTateTurbulentNusselt[float64], SiederTateTurbulentNusseltF32, htconv.SiederTateTurbulentNusselt[float32]},
		{"colburn_nusselt", ColburnNusselt, htconv.ColburnNusselt[float64], ColburnNusseltF32, htconv.ColburnNusselt[float32]},
		{"petukhov_nusselt", PetukhovNusselt, htconv.PetukhovNusselt[float64], PetukhovNusseltF32, htconv.PetukhovNusselt[float32]},
		{"hausen_nusselt", HausenNusselt, htconv.HausenNusselt[float64], HausenNusseltF32, htconv.HausenNusselt[float32]},
		{"sieder_tate_laminar_nusselt", SiederTateLaminarNusselt, htconv.SiederTateLaminarNusselt[float64], SiederTateLaminarNusseltF32, htconv.SiederTateLaminarNusselt[float32]},
		{"flat_plate_laminar_local_nusselt", FlatPlateLaminarLocalNusselt, htconv.FlatPlateLaminarLocalNusselt[float64], FlatPlateLaminarLocalNusseltF32, htconv.FlatPlateLaminarLocalNusselt[float32]},
		{"flat_plate_laminar_average_nusselt", FlatPlateLaminarAverageNusselt, htconv.FlatPlateLaminarAverageNusselt[float64], FlatPlateLaminarAverageNusseltF32, htconv.FlatPlateLaminarAverageNusselt[float32]},
		{"flat_plate_turbulent_local_nusselt", FlatPlateTurbulentLocalNusselt, htconv.FlatPlateTurbulentLocalNusselt[float64], FlatPlateTurbulentLocalNusseltF32, htconv.FlatPlateTurbulentLocalNusselt[float32]},
		{"flat_plate_mixed_average_nusselt", FlatPlateMixedAverageNusselt, htconv.FlatPlateMixedAverageNusselt[float64], FlatPlateMixedAverageNusseltF32, htconv.FlatPlateMixedAverageNusselt[float32]},
		{"churchill_ozoe_flat_plate_local_nusselt", ChurchillOzoeFlatPlateLocalNusselt, htconv.ChurchillOzoeFlatPlateLocalNusselt[float64], ChurchillOzoeFlatPlateLocalNusseltF32, htconv.ChurchillOzoeFlatPlateLocalNusselt[float32]},
		{"churchill_bernstein_cylinder_nusselt", ChurchillBernsteinCylinderNusselt, htconv.ChurchillBernsteinCylinderNusselt[float64], ChurchillBernsteinCylinderNusseltF32, htconv.ChurchillBernsteinCylinderNusselt[float32]},
		{"zukauskas_cylinder_nusselt", ZukauskasCylinderNusselt, htconv.ZukauskasCylinderNusselt[float64], ZukauskasCylinderNusseltF32, htconv.ZukauskasCylinderNusselt[float32]},
		{"whitaker_sphere_nusselt", WhitakerSphereNusselt, htconv.WhitakerSphereNusselt[float64], WhitakerSphereNusseltF32, htconv.WhitakerSphereNusselt[float32]},
		{"churchill_chu_vertical_plate_nusselt", ChurchillChuVerticalPlateNusselt, htconv.ChurchillChuVerticalPlateNusselt[float64], ChurchillChuVerticalPlateNusseltF32, htconv.ChurchillChuVerticalPlateNusselt[float32]},
		{"churchill_chu_vertical_plate_laminar_nusselt", ChurchillChuVerticalPlateLaminarNusselt, htconv.ChurchillChuVerticalPlateLaminarNusselt[float64], ChurchillChuVerticalPlateLaminarNusseltF32, htconv.ChurchillChuVerticalPlateLaminarNusselt[float32]},
		{"churchill_chu_horizontal_cylinder_nusselt", ChurchillChuHorizontalCylinderNusselt, htconv.ChurchillChuHorizontalCylinderNusselt[float64], ChurchillChuHorizontalCylinderNusseltF32, htconv.ChurchillChuHorizontalCylinderNusselt[float32]},
		{"churchill_sphere_natural_nusselt", ChurchillSphereNaturalNusselt, htconv.ChurchillSphereNaturalNusselt[float64], ChurchillSphereNaturalNusseltF32, htconv.ChurchillSphereNaturalNusselt[float32]},
		{"horizontal_plate_upper_hot_nusselt", HorizontalPlateUpperHotNusselt, htconv.HorizontalPlateUpperHotNusselt[float64], HorizontalPlateUpperHotNusseltF32, htconv.HorizontalPlateUpperHotNusselt[float32]},
		{"horizontal_plate_lower_hot_nusselt", HorizontalPlateLowerHotNusselt, htconv.HorizontalPlateLowerHotNusselt[float64], HorizontalPlateLowerHotNusseltF32, htconv.HorizontalPlateLowerHotNusselt[float32]},
		{"hollands_horizontal_enclosure_nusselt", HollandsHorizontalEnclosureNusselt, htconv.HollandsHorizontalEnclosureNusselt[float64], HollandsHorizontalEnclosureNusseltF32, htconv.HollandsHorizontalEnclosureNusselt[float32]},
		{"globe_dropkin_horizontal_enclosure_nusselt", GlobeDropkinHorizontalEnclosureNusselt, htconv.GlobeDropkinHorizontalEnclosureNusselt[float64], GlobeDropkinHorizontalEnclosureNusseltF32, htconv.GlobeDropkinHorizontalEnclosureNusselt[float32]},
		{"catton_vertical_enclosure_nusselt", CattonVerticalEnclosureNusselt, htconv.CattonVerticalEnclosureNusselt[float64], CattonVerticalEnclosureNusseltF32, htconv.CattonVerticalEnclosureNusselt[float32]},
		{"macgregor_emery_vertical_enclosure_nusselt", MacgregorEmeryVerticalEnclosureNusselt, htconv.MacgregorEmeryVerticalEnclosureNusselt[float64], MacgregorEmeryVerticalEnclosureNusseltF32, htconv.MacgregorEmeryVerticalEnclosureNusselt[float32]},
		{"concentric_cylinders_conductivity_ratio", ConcentricCylindersConductivityRatio, htconv.ConcentricCylindersConductivityRatio[float64], ConcentricCylindersConductivityRatioF32, htconv.ConcentricCylindersConductivityRatio[float32]},
		{"concentric_spheres_conductivity_ratio", ConcentricSpheresConductivityRatio, htconv.ConcentricSpheresConductivityRatio[float64], ConcentricSpheresConductivityRatioF32, htconv.ConcentricSpheresConductivityRatio[float32]},
		{"zukauskas_tube_bank_nusselt", ZukauskasTubeBankNusselt, htconv.ZukauskasTubeBankNusselt[float64], ZukauskasTubeBankNusseltF32, htconv.ZukauskasTubeBankNusselt[float32]},
		{"zukauskas_row_correction", ZukauskasRowCorrection, htconv.ZukauskasRowCorrection[float64], ZukauskasRowCorrectionF32, htconv.ZukauskasRowCorrection[float32]},
		{"tube_bank_max_velocity_ratio", TubeBankMaxVelocityRatio, htconv.TubeBankMaxVelocityRatio[float64], TubeBankMaxVelocityRatioF32, htconv.TubeBankMaxVelocityRatio[float32]},
	}
}

func number(t testing.TB, text string) float64 {
	t.Helper()
	v, ok, err := fixture.Float(text)
	if err != nil || !ok {
		t.Fatalf("bad fixture number %q: %v", text, err)
	}
	return v
}

// Fixture arguments follow the function signature; enums and row counts live in variant.
func inputs(t testing.TB, table *fixture.Table, row []string, f any) []reflect.Value {
	t.Helper()
	typ := reflect.TypeOf(f)
	a := make([]reflect.Value, typ.NumIn())
	variant := row[table.Col("variant")]
	parts := strings.Split(variant, "/")
	col := 1
	for i := range a {
		arg := reflect.New(typ.In(i)).Elem()
		switch {
		case arg.Kind() == reflect.Float32 || arg.Kind() == reflect.Float64:
			arg.SetFloat(number(t, row[table.Col("a"+strconv.Itoa(col))]))
			col++
		case arg.Kind() == reflect.Uint32:
			if len(parts) != 2 {
				t.Fatalf("missing rows: %q", variant)
			}
			rows, err := strconv.ParseUint(parts[1], 10, 32)
			if err != nil {
				t.Fatal(err)
			}
			arg.SetUint(rows)
		case arg.Kind() == reflect.Int:
			switch parts[0] {
			case "aligned", "to_fluid":
				arg.SetInt(0)
			case "staggered", "from_fluid":
				arg.SetInt(1)
			default:
				t.Fatalf("unknown variant %q", variant)
			}
		default:
			t.Fatalf("unsupported argument %v", typ.In(i))
		}
		a[i] = arg
	}
	return a
}

func call(f any, a []reflect.Value) (value float64, outOfRange string, err error) {
	out := reflect.ValueOf(f).Call(a)
	est := out[0]
	if !out[1].IsNil() {
		var ok bool
		err, ok = out[1].Interface().(error)
		if !ok {
			panic("reflected result does not implement error")
		}
	}
	return est.FieldByName("Value").Float(), est.FieldByName("OutOfRange").String(), err
}

func errorKind(err error) string {
	var invalid *htconv.InvalidInputError
	var noValue *htconv.NoValueError
	var out *htconv.OutOfRangeError
	switch {
	case err == nil:
		return "-"
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &noValue):
		return "NoValue"
	case errors.As(err, &out):
		return "OutOfRange:" + out.Name
	default:
		return err.Error()
	}
}

// Given every wrapped fixture row, when both implementations run, then errors, flags and bounds agree.
func TestFixtureAgreement(t *testing.T) {
	for _, width := range []string{"", "_f32"} {
		table, err := fixture.Read("../../tests/fixtures/values" + width + ".tsv")
		if err != nil {
			t.Fatal(err)
		}
		equal, values, total := 0, 0, 0
		for _, c := range agreementCases() {
			t.Run(c.name+width, func(t *testing.T) {
				rows := 0
				for _, row := range table.Rows {
					if row[table.Col("function")] != c.name {
						continue
					}
					rows++
					total++
					checkRow(t, table, row, &c, width, &equal, &values)
				}
				if rows == 0 {
					t.Fatal("no fixture rows")
				}
			})
		}
		t.Logf("%s: equal bits %d/%d value rows; total rows %d", width, equal, values, total)
	}
}

func checkRow(t *testing.T, table *fixture.Table, row []string, c *agreementCase, width string, equal, values *int) {
	t.Helper()
	cf, gf, eps := c.c64, c.go64, 0x1p-52
	if width != "" {
		cf, gf, eps = c.c32, c.go32, 0x1p-23
	}
	a := inputs(t, table, row, cf)
	cy, cr, ce := call(cf, a)
	gy, gr, ge := call(gf, a)
	get := func(name string) string { return row[table.Col(name)] }
	want := get("error")
	if errorKind(ce) != want || errorKind(ge) != want {
		t.Fatalf("%v: expected %s, cgo %v, Go %v", row, want, ce, ge)
	}
	if want != "-" {
		return
	}
	flag := get("range")
	if flag == "in" {
		flag = ""
	}
	if cr != flag || gr != flag {
		t.Fatalf("range cgo=%q Go=%q want=%q", cr, gr, flag)
	}
	oracle := number(t, get("o"))
	bound := number(t, get("k")) * eps * number(t, get("scale"))
	if !(math.Abs(cy-oracle) <= bound && math.Abs(gy-oracle) <= bound && math.Abs(gy-cy) <= 2*bound) {
		t.Fatalf("%v: cgo=%g Go=%g oracle=%g bound=%g", row, cy, gy, oracle, bound)
	}
	*values++
	if math.Float64bits(cy) == math.Float64bits(gy) {
		*equal++
	}
}

// Given eight concurrent callers, when valid and invalid calls mix, then each result belongs to its caller.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	start := make(chan struct{})
	for worker := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			<-start
			for i := range 100 {
				re, pr := float64(10000+worker*100+i), float64(worker+1)
				if worker%2 == 0 {
					re = -re
				} else if i%2 == 0 {
					pr = -pr
				}
				got, err := ColburnNusselt(re, pr)
				want, pureErr := htconv.ColburnNusselt(re, pr)
				if errorKind(err) != errorKind(pureErr) || (err == nil && math.Abs(got.Value-want.Value) > 32*0x1p-52*want.Value) {
					t.Errorf("worker %d: %+v %v; want %+v %v", worker, got, err, want, pureErr)
				}
			}
		}()
	}
	close(start)
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) (layout htconv.TubeLayout, args []float64) {
	b.Helper()
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] != name || row[table.Col("error")] != "-" {
			continue
		}
		layout = htconv.TubeLayoutAligned
		if row[table.Col("variant")] == "staggered" {
			layout = htconv.TubeLayoutStaggered
		}
		var a []float64
		for _, col := range []string{"a1", "a2", "a3", "a4", "a5"} {
			if text := row[table.Col(col)]; text != "-" {
				a = append(a, number(b, text))
			}
		}
		return layout, a
	}
	b.Fatal("missing good benchmark row")
	return 0, nil
}

func benchBank(b *testing.B, f func(htconv.TubeLayout, float64, float64, float64, float64) (htconv.Estimate[float64], error)) {
	layout, a := benchmarkArgs(b, "zukauskas_tube_bank_nusselt")
	b.ResetTimer()
	for range b.N {
		if _, err := f(layout, a[0], a[1], a[2], a[3]); err != nil {
			b.Fatal(err)
		}
	}
}

func benchAnnulus(b *testing.B, f func(float64, float64, float64) (htconv.Estimate[float64], error)) {
	_, a := benchmarkArgs(b, "concentric_cylinders_conductivity_ratio")
	b.ResetTimer()
	for range b.N {
		if _, err := f(a[0], a[1], a[2]); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkZukauskasTubeBankNusseltGo(b *testing.B) {
	benchBank(b, htconv.ZukauskasTubeBankNusselt[float64])
}
func BenchmarkZukauskasTubeBankNusseltCgo(b *testing.B) { benchBank(b, ZukauskasTubeBankNusselt) }
func BenchmarkConcentricCylindersConductivityRatioGo(b *testing.B) {
	benchAnnulus(b, htconv.ConcentricCylindersConductivityRatio[float64])
}

func BenchmarkConcentricCylindersConductivityRatioCgo(b *testing.B) {
	benchAnnulus(b, ConcentricCylindersConductivityRatio)
}

// Given encoded C failures, when mapped, then Go errors preserve names, reasons and status kinds.
func TestStatusErrors(t *testing.T) {
	for _, c := range []struct {
		code        int32
		field, want string
	}{
		{513, "", "InvalidInput:pr"},
		{257, "rust_field", "InvalidInput:rust_field"},
		{2, "", "NoValue"},
		{515, "", "OutOfRange:pr"},
	} {
		err := statusError(c.code, c.field, "detail reason", "re pr")
		if errorKind(err) != c.want {
			t.Errorf("%d: %v", c.code, err)
		}
		if c.code&255 != 3 && !strings.Contains(err.Error(), "detail reason") {
			t.Error(err)
		}
	}
	for code, name := range map[int32]string{4: "null_pointer", 5: "panic", 6: "unknown_error", 7: "unknown"} {
		if err := statusError(code, "", "", ""); !strings.Contains(err.Error(), name) || !strings.Contains(err.Error(), strconv.Itoa(int(code))) {
			t.Error(err)
		}
	}
}

// Given enum values outside the C width, when converted, then they remain invalid.
func TestInvalidEnums(t *testing.T) {
	for _, bad := range []int{-1, 2, int(int64(1) << (strconv.IntSize - 2))} {
		_, err := DittusBoelterNusselt(1e4, 1, htconv.HeatFlow(bad))
		_, narrow := DittusBoelterNusseltF32(1e4, 1, htconv.HeatFlow(bad))
		_, bank := ZukauskasRowCorrection(htconv.TubeLayout(bad), 1)
		if errorKind(err) != "InvalidInput:heat_flow" || errorKind(narrow) != "InvalidInput:heat_flow" || errorKind(bank) != "InvalidInput:layout" {
			t.Fatalf("%d: %v %v %v", bad, err, narrow, bank)
		}
	}
}

// D5.4 and D5.9: given a C failure and a flagged estimate, when mapped, then Go errors match their sentinels.
func TestCgoErrorSentinels(t *testing.T) {
	_, err := ColburnNusselt(-1, 0.7)
	if !errors.Is(err, htconv.ErrInvalidInput) || errors.Is(err, htconv.ErrNoValue) {
		t.Fatalf("invalid: %v", err)
	}
	var inv *htconv.InvalidInputError
	if !errors.As(err, &inv) || inv.Name != "re" || inv.Reason == "" {
		t.Fatalf("identity: %v", err)
	}
	est, err := ColburnNusselt(1e3, 0.7)
	if err != nil || est.OutOfRange != "re" {
		t.Fatalf("flag: %v %v", est, err)
	}
	if _, err := est.Checked(); !errors.Is(err, htconv.ErrOutOfRange) {
		t.Fatal(err)
	}
	if err := statusError(1, "", "", ""); !errors.Is(err, htconv.ErrInvalidInput) {
		t.Fatal(err)
	}
	if err := statusError(2, "", "r", ""); !errors.Is(err, htconv.ErrNoValue) {
		t.Fatal(err)
	}
	for _, code := range []int32{4, 5, 6} {
		err := statusError(code, "", "", "")
		if err == nil || errors.Is(err, htconv.ErrInvalidInput) || errors.Is(err, htconv.ErrNoValue) || errors.Is(err, htconv.ErrOutOfRange) {
			t.Fatalf("%d: C-only kind must be a distinct error: %v", code, err)
		}
	}
}
