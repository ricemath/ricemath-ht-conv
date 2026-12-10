package htconv

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the module folder (the folder with go.mod),
// found upward from the working folder of the test.
func repoRoot() string {
	dir, err := os.Getwd()
	if err != nil {
		return ""
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return ""
		}
		dir = parent
	}
}

// repoT is the part of testing.TB that repoPath needs.
type repoT interface {
	Helper()
	Fatalf(string, ...any)
	Skipf(string, ...any)
}

// repoPath returns the path of rel (from the repository root) or skips the test.
// With RICEMATH_REPO_TESTS=1 a missing path fails the test.
func repoPath(t repoT, rel string) string {
	t.Helper()
	if root := repoRoot(); root != "" {
		path := filepath.Join(root, filepath.FromSlash(rel))
		if _, err := os.Stat(path); err == nil {
			return path
		}
	}
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found, and RICEMATH_REPO_TESTS=1", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
	return ""
}

// repoFile reads a file of the repository, given as a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return data
}

// repoDir opens a folder of the repository, given as a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
