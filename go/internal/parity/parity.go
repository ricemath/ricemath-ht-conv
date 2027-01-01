// Package parity compares a shared corpus with typed Go binding functions.
package parity

import (
	"bufio"
	"fmt"
	"math"
	"os"
	"reflect"
	"strconv"
	"strings"
)

// Check returns every exact difference. Missing functions are errors even when no rows run.
func Check(path string, functions map[string][2]any) ([]string, error) {
	f, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	seen := make(map[string]int)
	var differences []string
	scanner := bufio.NewScanner(f)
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
		fn := reflect.ValueOf(funcs[index])
		seen[cells[0]]++
		for _, cell := range cells[1:] {
			fields := strings.Split(cell, "|")
			if len(fields) != 5 {
				return nil, fmt.Errorf("bad case %s", cells[0])
			}
			raw := strings.Split(fields[0], ",")
			vals := make([]float64, len(raw))
			for i, s := range raw {
				u, e := strconv.ParseUint(s, 16, 64)
				if e != nil {
					return nil, e
				}
				vals[i] = math.Float64frombits(u)
			}
			args := make([]reflect.Value, fn.Type().NumIn())
			pos := 0
			n := len(vals)
			var reals []float64
			for i := 0; i < fn.Type().NumIn(); i++ {
				k := fn.Type().In(i).Kind()
				if k == reflect.Int || k == reflect.Bool || k == reflect.Uint32 {
					n--
				}
			}
			reals = append(reals, vals...)
			if n < len(vals) {
				if fn.Type().In(0).Kind() == reflect.Int {
					reals = reals[1:]
				} else {
					reals = reals[:len(reals)-1]
				}
			}
			sliceIndex := 0
			for i := range args {
				a := reflect.New(fn.Type().In(i)).Elem()
				switch a.Kind() {
				case reflect.Float32, reflect.Float64:
					a.SetFloat(vals[pos])
					pos++
				case reflect.Int:
					a.SetInt(int64(vals[pos]))
					pos++
				case reflect.Uint32:
					a.SetUint(uint64(vals[pos]))
					pos++
				case reflect.Bool:
					a.SetBool(vals[pos] != 0)
					pos++
				case reflect.Struct:
					if a.NumField() == 2 && a.Type().Field(1).Name == "StdDev" {
						a.Field(0).SetFloat(vals[pos])
						a.Field(1).SetFloat(0.000001)
						pos++
					} else {
						for j := 0; j < a.NumField(); j++ {
							a.Field(j).SetFloat(vals[pos])
							pos++
						}
					}
				case reflect.Slice:
					if a.Type().Elem().Kind() == reflect.Slice {
						break
					}
					a = reflect.MakeSlice(a.Type(), len(reals), len(reals))
					for j, v := range reals {
						if sliceIndex == 1 {
							v = 0.000001
						}
						a.Index(j).SetFloat(v)
					}
					sliceIndex++
				default:
					return nil, fmt.Errorf("unsupported %s argument %v", pair[0], a.Type())
				}
				args[i] = a
			}
			out := fn.Call(args)
			kind, detail, flag := "ok", "", ""
			var bits, sdBits uint64
			if !out[1].IsNil() {
				e := out[1].Interface().(error).Error()
				if strings.HasPrefix(e, "invalid input ") {
					kind = "invalid"
					detail = strings.TrimPrefix(e, "invalid input ")
				} else {
					kind = "no_value"
					detail = strings.TrimPrefix(e, "no value: ")
				}
			} else {
				value := out[0]
				if value.Kind() == reflect.Struct {
					if v := value.FieldByName("OutOfRange"); v.IsValid() {
						flag = v.String()
					}
					if v := value.FieldByName("StdDev"); v.IsValid() {
						if index == 1 {
							sdBits = uint64(math.Float32bits(float32(v.Float())))
						} else {
							sdBits = math.Float64bits(v.Float())
						}
					}
					if v := value.FieldByName("Warning"); v.IsValid() && !v.IsNil() {
						flag = "near_limit:" + v.Elem().FieldByName("Input").String()
					}
					value = value.FieldByName("Value")
				}
				if index == 1 {
					bits = uint64(math.Float32bits(float32(value.Float())))
				} else {
					bits = math.Float64bits(value.Float())
				}
			}
			expected := strings.Split(fields[1], ",")
			want, e := strconv.ParseUint(expected[0], 16, 64)
			if e != nil {
				return nil, e
			}
			wantSD, e := strconv.ParseUint(expected[1], 16, 64)
			if e != nil {
				return nil, e
			}
			if kind != fields[2] || detail != fields[3] || flag != fields[4] || (kind == "ok" && (bits != want || sdBits != wantSD)) {
				differences = append(differences, fmt.Sprintf("%s input=%s Rust=%s/%s/%s/%s Go=%x,%x/%s/%s/%s", cells[0], fields[0], fields[1], fields[2], fields[3], fields[4], bits, sdBits, kind, detail, flag))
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
