package htconv

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ht-conv-rust/go/internal/fixture"
)

type replayReport struct {
	rows, errorRows, flaggedRows, xRows, monoSteps int
	worst                                          float64
}

type replaySink interface {
	Helper()
	Errorf(string, ...any)
	Logf(string, ...any)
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
	path := "../tests/fixtures/values.tsv"
	if is32[T]() {
		path = "../tests/fixtures/values_f32.tsv"
	}
	table, err := fixture.Read(path)
	if err != nil {
		panic(err)
	}
	report, failures := replayTable(table, name, f)
	if len(failures) > 0 {
		t.Errorf("failed rows: %s %s\n%s", path, name, strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: %+v", path, name, report)
	return report
}

func replayTable[T Float](table *fixture.Table, name string, f func(string, []T) (Estimate[T], error)) (replayReport, []string) {
	report := replayReport{}
	var failures []string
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
			if !replayError(get("error"), err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, get("error"), err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected value, got %v", at, err))
			continue
		}
		y, bound, checks := replayValue[T](get, est, &report)
		for _, check := range checks {
			failures = append(failures, at+": "+check)
		}
		if get("mono") == "up" {
			key := strings.Join([]string{get("variant"), get("a2"), get("a3"), get("a4"), get("a5")}, "\t")
			if prev, ok := last[key]; ok {
				report.monoSteps++
				if prev[0]-y > 2*math.Max(bound, prev[1]) || math.IsNaN(y) {
					failures = append(failures, at+": route P: not rising")
				}
			}
			last[key] = [2]float64{y, bound}
		}
	}
	if report.rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	if report.errorRows+report.flaggedRows > report.rows || report.xRows+report.monoSteps > 2*report.rows || !isFinite(report.worst) {
		failures = append(failures, "inconsistent report")
	}
	return report, failures
}

func replayError(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *InvalidInputError
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

func replayValue[T Float](get func(string) string, est Estimate[T], r *replayReport) (float64, float64, []string) {
	var failures []string
	o, y := num(get("o")), float64(est.Value)
	flag := get("range")
	if flag == "in" {
		flag = ""
	} else {
		r.flaggedRows++
	}
	if est.OutOfRange != flag {
		failures = append(failures, fmt.Sprintf("range: got %q, expected %q", est.OutOfRange, flag))
	}
	unit := float64(epsilon[T]()) * num(get("scale"))
	bound := num(get("k")) * unit
	if unit > 0 {
		r.worst = math.Max(r.worst, math.Abs(y-o)/unit)
	}
	if math.Abs(y-o) > bound || math.IsNaN(y) {
		failures = append(failures, fmt.Sprintf("route O: got %e, oracle %e, bound %e", y, o, bound))
	}
	if x, ok := opt(get("x")); ok {
		r.xRows++
		if math.Abs(y-x) > bound+math.Abs(x-o) || math.IsNaN(y) {
			failures = append(failures, fmt.Sprintf("route X: got %e, ht %e", y, x))
		}
	}
	return y, bound, failures
}

// The cylinder supplement has comment-only headers; retain every data line, including the first.
func replayCylinderMore[T Float](t *testing.T) {
	t.Helper()
	path := "../tests/data/cylinder_more.tsv"
	if is32[T]() {
		path = "../tests/data/cylinder_more_f32.tsv"
	}
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	r := replayReport{}
	var failures []string
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		row := strings.Split(line, "\t")
		r.rows++
		est, err := cylinderValue(row[0], T(num(row[1])), T(num(row[2])), T(num(row[3])))
		if row[7] != "-" {
			r.errorRows++
			if !replayError("InvalidInput:"+row[7], err) {
				failures = append(failures, line+": wrong error")
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: %v", line, err))
			continue
		}
		for _, failure := range checkCylinderMoreValue(row, est, &r) {
			failures = append(failures, line+": "+failure)
		}
	}
	if r.rows != 140 || r.errorRows != 38 || r.rows-r.errorRows != 102 {
		failures = append(failures, "wrong supplement row counts")
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s\n%s", path, strings.Join(failures, "\n"))
	}
	t.Logf("%s: %+v", path, r)
}

func checkCylinderMoreValue[T Float](row []string, est Estimate[T], r *replayReport) []string {
	var failures []string
	o, y := num(row[4]), float64(est.Value)
	unit := float64(epsilon[T]()) * math.Abs(o)
	r.worst = math.Max(r.worst, math.Abs(y-o)/unit)
	if math.Abs(y-o) > num(row[6])*unit || math.IsNaN(y) {
		failures = append(failures, "route O")
	}
	flag := row[8]
	if flag == "-" {
		flag = ""
	} else {
		r.flaggedRows++
	}
	if est.OutOfRange != flag {
		failures = append(failures, "range")
	}
	if !is32[T]() {
		r.xRows++
		x := num(row[5])
		if math.Abs(y-x) > 1e-12*math.Abs(x) || math.IsNaN(y) {
			failures = append(failures, "route X")
		}
	}
	return failures
}

type replayCapture struct{ message string }

func (*replayCapture) Helper()                          {}
func (c *replayCapture) Errorf(format string, a ...any) { c.message = fmt.Sprintf(format, a...) }
func (*replayCapture) Logf(string, ...any)              {}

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
