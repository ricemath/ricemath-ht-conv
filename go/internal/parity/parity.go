// Package parity compares a shared corpus with typed Go binding functions.
package parity

import (
	"bufio"
	"bytes"
	"compress/gzip"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"runtime"
	"strconv"
	"strings"
)

// ReadCorpus reads plain or gzip-compressed Rust results.
func ReadCorpus(path string) ([]byte, error) {
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil || !strings.HasSuffix(path, ".gz") {
		return data, err
	}
	reader, err := gzip.NewReader(bytes.NewReader(data))
	if err != nil {
		return nil, err
	}
	data, err = io.ReadAll(reader)
	closeErr := reader.Close()
	if err != nil {
		return nil, err
	}
	return data, closeErr
}

// Check returns every exact difference and rejects missing or duplicate functions.
func Check(path string, functions map[string][2]any) ([]string, error) {
	data, err := ReadCorpus(path)
	if err != nil {
		return nil, err
	}
	seen := make(map[string]int)
	var differences []string
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	scanner.Buffer(make([]byte, 4096), 4*1024*1024)
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		cells := strings.Split(line, "\t")
		pair := strings.Split(cells[0], "/")
		if len(pair) != 2 {
			return nil, fmt.Errorf("bad group %s", cells[0])
		}
		funcs, ok := functions[pair[0]]
		if !ok {
			continue
		}
		index := 0
		if pair[1] == "32" {
			index = 1
		}
		seen[cells[0]]++
		for _, cell := range cells[1:] {
			difference, err := compare(cells[0], cell, funcs[index], index)
			if err != nil {
				return nil, err
			}
			if difference != "" {
				differences = append(differences, difference)
			}
		}
	}
	if err := scanner.Err(); err != nil {
		return nil, err
	}
	for name := range functions {
		for _, width := range []string{"64", "32"} {
			if seen[name+"/"+width] != 1 {
				return nil, fmt.Errorf("missing or duplicate function %s/%s", name, width)
			}
		}
	}
	return differences, nil
}

func compare(name, cell string, f any, index int) (string, error) {
	fields := strings.Split(cell, "|")
	if len(fields) != 5 {
		return "", fmt.Errorf("bad case %s", name)
	}
	raw := strings.FieldsFunc(fields[0], func(r rune) bool { return r == ',' })
	vals := make([]float64, len(raw))
	for i, s := range raw {
		u, err := strconv.ParseUint(s, 16, 64)
		if err != nil {
			return "", err
		}
		vals[i] = math.Float64frombits(u)
	}
	fn := reflect.ValueOf(f)
	mode := 0
	if strings.HasSuffix(strings.Split(name, "/")[0], "_propagate") {
		mode = int(vals[len(vals)-1])
		vals = vals[:len(vals)-1]
	}
	args, err := arguments(fn.Type(), vals, mode)
	if err != nil {
		return "", err
	}
	out := fn.Call(args)
	kind, detail, flag, bits, sdBits := output(out, index)
	want := fmt.Sprintf("%x,%x", bits, sdBits)
	if kind != fields[2] || detail != fields[3] || flag != fields[4] || (kind == "ok" && want != fields[1]) {
		return fmt.Sprintf("%s input=%s Rust=%s/%s/%s/%s Go=%s/%s/%s/%s", name, fields[0], fields[1], fields[2], fields[3], fields[4], want, kind, detail, flag), nil
	}
	return "", nil
}

func arguments(typ reflect.Type, vals []float64, mode int) ([]reflect.Value, error) {
	args := make([]reflect.Value, typ.NumIn())
	if len(args) == 0 {
		return args, nil
	}
	reals := vals
	if typ.In(0).Kind() == reflect.Int {
		reals = vals[1:]
	} else if typ.In(typ.NumIn()-1).Kind() == reflect.Int || typ.In(typ.NumIn()-1).Kind() == reflect.Bool {
		reals = vals[:len(vals)-1]
	}
	pos, sliceIndex := 0, 0
	for i := range args {
		a := reflect.New(typ.In(i)).Elem()
		switch {
		case a.Kind() == reflect.Float32 || a.Kind() == reflect.Float64:
			a.SetFloat(vals[pos])
			pos++
		case a.Kind() == reflect.Int:
			a.SetInt(int64(vals[pos]))
			pos++
		case a.Kind() == reflect.Uint32:
			a.SetUint(uint64(vals[pos]))
			pos++
		case a.Kind() == reflect.Bool:
			a.SetBool(vals[pos] != 0)
			pos++
		case a.Kind() == reflect.Struct:
			pos = structure(a, vals, pos)
		case a.Kind() == reflect.Slice:
			a = sliceArgument(a, reals, sliceIndex, mode)
			if a.Type().Elem().Kind() != reflect.Slice {
				if sliceIndex == 0 {
					pos += len(reals)
				}
				sliceIndex++
			}
		default:
			return nil, fmt.Errorf("unsupported argument %v", a.Type())
		}
		args[i] = a
	}
	return args, nil
}

func sliceArgument(a reflect.Value, reals []float64, index, mode int) reflect.Value {
	if a.Type().Elem().Kind() == reflect.Slice {
		if mode != 2 {
			return a
		}
		a = reflect.MakeSlice(a.Type(), len(reals), len(reals))
		for j := range reals {
			a.Index(j).Set(reflect.MakeSlice(a.Type().Elem(), len(reals), len(reals)))
		}
		return a
	}
	a = reflect.MakeSlice(a.Type(), len(reals), len(reals))
	for j, v := range reals {
		if index == 1 {
			v = 0.000001
			if mode == 1 && j == 0 {
				v = -1
			}
		}
		a.Index(j).SetFloat(v)
	}
	return a
}

func structure(a reflect.Value, vals []float64, pos int) int {
	if a.NumField() == 2 && a.Type().Field(1).Name == "StdDev" {
		a.Field(0).SetFloat(vals[pos])
		a.Field(1).SetFloat(0.000001)
		return pos + 1
	}
	for j := 0; j < a.NumField(); j++ {
		a.Field(j).SetFloat(vals[pos])
		pos++
	}
	return pos
}

func output(out []reflect.Value, index int) (kind, detail, flag string, bits, sdBits uint64) {
	kind = "ok"
	if len(out) > 1 && !out[1].IsNil() {
		e, ok := out[1].Interface().(error)
		if !ok {
			return "bad_error", "binding returned a non-error", "", 0, 0
		}
		detail = e.Error()
		if strings.HasPrefix(detail, "std_dev") {
			input := reflect.ValueOf(e).Elem().FieldByName("Input").String()
			return "bad_std_dev", "std_dev: std_dev must be finite and not negative", "arg:" + input, 0, 0
		}
		if strings.HasPrefix(detail, "correlation matrix ") {
			return "bad_correlation", "corr: " + strings.TrimPrefix(detail, "correlation matrix "), "", 0, 0
		}

		if strings.HasPrefix(detail, "invalid input ") {
			return "invalid", strings.TrimPrefix(detail, "invalid input "), "", 0, 0
		}
		detail = strings.TrimPrefix(detail, "no value: ")
		detail = strings.TrimPrefix(detail, "unavailable: ")
		return "no_value", detail, "", 0, 0
	}
	value := out[0]
	if value.Kind() == reflect.Struct {
		if v := value.FieldByName("OutOfRange"); v.IsValid() {
			flag = v.String()
		}
		if v := value.FieldByName("StdDev"); v.IsValid() {
			sdBits = floatBits(v.Float(), index)
		}
		if v := value.FieldByName("Warning"); v.IsValid() && !v.IsNil() {
			flag = "near_limit:" + v.Elem().FieldByName("Input").String()
		}
		value = value.FieldByName("Value")
	}
	return kind, detail, flag, floatBits(value.Float(), index), sdBits
}

func floatBits(value float64, index int) uint64 {
	if index == 1 {
		return uint64(math.Float32bits(float32(value)))
	}
	return math.Float64bits(value)
}

// Inventory rejects an exported numerical function absent from the dispatch registry.
func Inventory(folder string, functions map[string][2]any) error {
	registered := make(map[string]bool)
	for _, pair := range functions {
		for _, f := range pair {
			name := runtime.FuncForPC(reflect.ValueOf(f).Pointer()).Name()
			name = strings.Split(name, "[")[0]
			registered[name[strings.LastIndex(name, ".")+1:]] = true
		}
	}
	paths, err := filepath.Glob(filepath.Join(folder, "*.go"))
	if err != nil {
		return err
	}
	for _, path := range paths {
		if strings.HasSuffix(path, "_test.go") {
			continue
		}
		file, err := parser.ParseFile(token.NewFileSet(), path, nil, 0)
		if err != nil {
			return err
		}
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || !fn.Name.IsExported() || fn.Type.Results == nil {
				continue
			}
			if numericalResult(fn.Type.Results.List[0].Type) && !registered[fn.Name.Name] {
				return fmt.Errorf("missing function %s in parity registry", fn.Name.Name)
			}
		}
	}
	return nil
}

func numericalResult(expr ast.Expr) bool {
	if indexed, ok := expr.(*ast.IndexExpr); ok {
		expr = indexed.X
	}
	if selected, ok := expr.(*ast.SelectorExpr); ok {
		expr = selected.Sel
	}
	named, ok := expr.(*ast.Ident)
	return ok && (named.Name == "Estimate" || named.Name == "Uncertain" || named.Name == "T")
}
