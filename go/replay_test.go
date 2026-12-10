package htconv

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"ricemath.com/ht-conv/internal/fixture"
)

type replayChecks []string

func (c *replayChecks) check(ok bool, format string, a ...any) {
	if !ok {
		*c = append(*c, fmt.Sprintf(format, a...))
	}
}

type replayReport struct {
	rows, errorRows, flaggedRows, xRows, monoSteps int
	worst                                          float64
}

type replaySink interface {
	Helper()
	Errorf(string, ...any)
	Logf(string, ...any)
	Fatalf(string, ...any)
	Skipf(string, ...any)
}

// num accepts the fixture's nan, inf, -inf and shortest round-trip decimal text.
func num(field string) float64 {
	v, ok, err := fixture.Float(field)
	if err != nil || !ok {
		panic(fmt.Sprintf("bad number %q: %v", field, err))
	}
	return v
}

// opt treats a dash as absent; args rounds a1..a5 to the tested float width.
func opt(field string) (float64, bool) {
	if field == "-" {
		return 0, false
	}
	return num(field), true
}

func args[T Float](table *fixture.Table, row []string) []T {
	a := make([]T, 0, 5)
	for _, name := range []string{"a1", "a2", "a3", "a4", "a5"} {
		if v, ok := opt(row[table.Col(name)]); ok {
			a = append(a, T(v))
		}
	}
	return a
}

func replay1[T Float](t replaySink, name string, f func(T) (Estimate[T], error)) replayReport {
	return replay(t, name, func(_ string, a []T) (Estimate[T], error) { return f(a[0]) })
}

func replay2[T Float](t replaySink, name string, f func(T, T) (Estimate[T], error)) replayReport {
	return replay(t, name, func(_ string, a []T) (Estimate[T], error) { return f(a[0], a[1]) })
}

func replay3[T Float](t replaySink, name string, f func(T, T, T) (Estimate[T], error)) replayReport {
	return replay(t, name, func(_ string, a []T) (Estimate[T], error) { return f(a[0], a[1], a[2]) })
}

// replay accepts any argument shape through variant and a1..a5; replay1/2/3 adapt plain functions.
// O: |y-o| <= k*eps*scale. X: |y-x| <= bound+|x-o|. P: steps may fall
// by at most twice the larger adjacent bound, grouped by variant and a2..a5.
// Error kinds/names and range flags must match exactly. All failures share one Errorf.
func replay[T Float](t replaySink, name string, f func(string, []T) (Estimate[T], error)) replayReport {
	t.Helper()
	path, table := replayFixture[T](t, "testdata/fixtures/values")
	report, failures := replayTable(table, name, f, 0)
	if len(failures) > 0 {
		t.Errorf("failed rows: %s %s\n%s", path, name, strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: %+v", path, name, report)
	return report
}

// replayFixture reads a table. A stem that starts with "testdata/" is read in go/;
// any other stem is a path from the repository root (a repository-only test).
func replayFixture[T Float](t repoT, stem string) (string, *fixture.Table) {
	t.Helper()
	if is32[T]() {
		stem += "_f32"
	}
	path := stem + ".tsv"
	if !strings.HasPrefix(stem, "testdata/") {
		path = repoPath(t, path)
	}
	table, err := fixture.Read(path)
	if err != nil {
		panic(err)
	}
	return path, table
}

func replayTable[T Float](table *fixture.Table, name string, f func(string, []T) (Estimate[T], error), xRelative float64) (replayReport, replayChecks) {
	report := replayReport{}
	var failures replayChecks
	last := make(map[string][2]float64)
	for _, row := range table.Rows {
		get := func(c string) string { return row[table.Col(c)] }
		if get("function") != name {
			continue
		}
		report.rows++
		a := args[T](table, row)
		at := fmt.Sprintf("%s variant=%s args=%v", name, get("variant"), a)
		est, err := f(get("variant"), a)
		if get("error") != "-" {
			report.errorRows++
			failures.check(replayError(get("error"), err), "%s: expected %s, got %v", at, get("error"), err)
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected value, got %v", at, err))
			continue
		}
		y, bound := replayValue(get, est, &report, xRelative, at, &failures)
		if get("mono") == "up" {
			key := strings.Join([]string{get("variant"), get("a2"), get("a3"), get("a4"), get("a5")}, "\t")
			if prev, ok := last[key]; ok {
				report.monoSteps++
				failures.check(prev[0]-y <= 2*math.Max(bound, prev[1]), "%s: route P: not rising", at)
			}
			last[key] = [2]float64{y, bound}
		}
	}
	failures.check(report.rows > 0, "no rows of %s", name)
	failures.check(report.errorRows+report.flaggedRows <= report.rows && report.xRows+report.monoSteps <= 2*report.rows && isFinite(report.worst), "inconsistent report")
	return report, failures
}

func replayError(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

func replayValue[T Float](get func(string) string, est Estimate[T], r *replayReport, xRelative float64, at string, failures *replayChecks) (y, bound float64) {
	o := num(get("o"))
	y = float64(est.Value)
	flag := get("range")
	if flag == "in" {
		flag = ""
	} else {
		r.flaggedRows++
	}
	failures.check(est.OutOfRange == flag, "%s: range: got %q, expected %q", at, est.OutOfRange, flag)
	unit := float64(epsilon[T]()) * num(get("scale"))
	bound = num(get("k")) * unit
	if unit > 0 {
		r.worst = math.Max(r.worst, math.Abs(y-o)/unit)
	}
	failures.check(math.Abs(y-o) <= bound, "%s: route O: got %e, oracle %e, bound %e", at, y, o, bound)
	if x, ok := opt(get("x")); ok {
		r.xRows++
		xBound := bound + math.Abs(x-o)
		if xRelative > 0 {
			xBound = xRelative * math.Abs(x)
		}
		failures.check(math.Abs(y-x) <= xBound, "%s: route X: got %e, ht %e", at, y, x)
	}
	return y, bound
}

// Normalize supplement rows for shared checks; X is 1e-12 relative in float64, absent in float32.
func replayCylinderMore[T Float](t *testing.T) {
	t.Helper()
	path, raw := replayFixture[T](t, "tests/data/cylinder_more")
	table := &fixture.Table{Columns: strings.Fields("function variant a1 a2 a3 a4 a5 error o scale k range x mono")}
	// The supplement has no column header: Read retained its first row as Columns.
	for _, r := range append([][]string{raw.Columns}, raw.Rows...) {
		e, flag, x := "-", r[8], r[5]
		if r[7] != "-" {
			e = "InvalidInput:" + r[7]
		}
		if flag == "-" {
			flag = "in"
		}
		if is32[T]() {
			x = "-"
		}
		table.Rows = append(table.Rows, []string{"cylinder_more", r[0], r[1], r[2], r[3], "-", "-", e, r[4], r[4], r[6], flag, x, "-"})
	}
	functions := map[string]func(T, T, T) (Estimate[T], error){
		"fand_cylinder_nusselt":               func(re, pr, _ T) (Estimate[T], error) { return FandCylinderNusselt(re, pr) },
		"perkins_leppert_cylinder_nusselt":    PerkinsLeppertCylinderNusselt[T],
		"sanitjai_goldstein_cylinder_nusselt": func(re, pr, _ T) (Estimate[T], error) { return SanitjaiGoldsteinCylinderNusselt(re, pr) },
	}
	r, failures := replayTable(table, "cylinder_more", func(name string, a []T) (Estimate[T], error) {
		return functions[name](a[0], a[1], a[2])
	}, 1e-12)
	failures.check(r.rows == 140 && r.errorRows == 38, "wrong supplement row counts")
	if len(failures) > 0 {
		t.Errorf("failed rows: %s\n%s", path, strings.Join(failures, "\n"))
	}
	t.Logf("%s: %+v", path, r)
}

type replayCapture struct{ message string }

func (*replayCapture) Helper()                          {}
func (c *replayCapture) Errorf(format string, a ...any) { c.message = fmt.Sprintf(format, a...) }
func (*replayCapture) Logf(string, ...any)              {}
func (c *replayCapture) Fatalf(format string, a ...any) { c.message = fmt.Sprintf(format, a...) }
func (*replayCapture) Skipf(string, ...any)             {}

// Given a perturbed result, when replay checks it, then failures start with "failed rows".
func TestReplayRejectsPerturbedValueAndMissingRows(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		capture := &replayCapture{}
		replay3(capture, "concentric_cylinders_conductivity_ratio", func(ra, pr, r float64) (Estimate[float64], error) {
			e, err := ConcentricCylindersConductivityRatio(ra, pr, r)
			e.Value *= factor
			return e, err
		})
		if !strings.HasPrefix(capture.message, "failed rows") || !strings.Contains(capture.message, "route O") {
			t.Fatal(capture.message)
		}
	}
	capture := &replayCapture{}
	replay1(capture, "missing_function", func(v float64) (Estimate[float64], error) { return Estimate[float64]{Value: v}, nil })
	if !strings.Contains(capture.message, "no rows") {
		t.Fatal(capture.message)
	}
}

// D5.9 and D5.11: given shared items and errors, when consumed, then meanings and errors.Is hold.
func TestSharedItemsAndErrorIdentity(t *testing.T) {
	if Version != "0.1.1" || HeatFlowToFluid != 0 || HeatFlowFromFluid != 1 || TubeLayoutAligned != 0 || TubeLayoutStaggered != 1 {
		t.Fatal("shared constants changed")
	}
	if HeatFlow(7).String() != "HeatFlow(7)" || TubeLayout(7).String() != "TubeLayout(7)" || HeatFlowToFluid.String() == "" || TubeLayoutStaggered.String() == "" {
		t.Fatal("string methods")
	}
}

// D5.11: given estimates and failing calls, when checked, then errors.Is and errors.As hold.
func TestErrorIdentity(t *testing.T) {
	in := Estimate[float64]{Value: 3}
	if v, err := in.Checked(); v != 3 || err != nil || !in.InRange() {
		t.Fatal("in range")
	}
	out := Estimate[float32]{Value: 3, OutOfRange: "re"}
	v, err := out.Checked()
	var oor *OutOfRangeError
	if v != 0 || !errors.Is(err, ErrOutOfRange) || !errors.As(err, &oor) || oor.Name != "re" || out.InRange() {
		t.Fatalf("checked: %v %v", v, err)
	}
	_, err = ColburnNusselt[float64](-1, 0.7)
	var inv *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || errors.Is(err, ErrNoValue) || !errors.As(err, &inv) || inv.Name != "re" || inv.Reason == "" {
		t.Fatalf("invalid: %v", err)
	}
	if e := (&NoValueError{Reason: "r"}); !errors.Is(e, ErrNoValue) || errors.Is(e, ErrInvalidInput) || !strings.Contains(e.Error(), "r") {
		t.Fatal("no value")
	}
}
