package parity

import (
	"os"
	"path/filepath"
	"testing"
)

func TestReadCorpusErrors(t *testing.T) {
	data, err := os.ReadFile("../../testdata/sverif/rust_parity.tsv.gz")
	if err != nil {
		t.Fatal(err)
	}
	for name, contents := range map[string][]byte{
		"bad-header": []byte("not gzip"),
		"truncated":  data[:len(data)-8],
	} {
		t.Run(name, func(t *testing.T) {
			path := filepath.Join(t.TempDir(), "invalid.tsv.gz")
			if err := os.WriteFile(path, contents, 0o600); err != nil {
				t.Fatal(err)
			}
			if _, err := ReadCorpus(path); err == nil {
				t.Fatal("invalid compressed corpus was accepted")
			}
		})
	}
	if _, err := ReadCorpus(filepath.Join(t.TempDir(), "missing.tsv.gz")); err == nil {
		t.Fatal("missing corpus was accepted")
	}
}
