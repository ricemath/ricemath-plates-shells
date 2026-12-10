package platesshells

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of go/ (the folder that holds this test file's module).
func repoRoot() string {
	dir, err := os.Getwd()
	if err != nil {
		return ""
	}
	for d := dir; ; d = filepath.Dir(d) {
		if _, err := os.Stat(filepath.Join(d, "go.mod")); err == nil {
			return filepath.Dir(d)
		}
		if filepath.Dir(d) == d {
			return ""
		}
	}
}

func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: missing", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file by its path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	root := repoRoot()
	if root == "" {
		repoMissing(t, rel)
		return nil
	}
	b, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
		return nil
	}
	return b
}

// repoDir opens a folder by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	root := repoRoot()
	if root != "" {
		p := filepath.Join(root, filepath.FromSlash(rel))
		if st, err := os.Stat(p); err == nil && st.IsDir() {
			return os.DirFS(p)
		}
	}
	repoMissing(t, rel)
	return nil
}

func TestRepoDirHoldsGoDoc(t *testing.T) {
	if _, err := fs.Stat(repoDir(t, "docs"), "go.md"); err != nil {
		t.Fatal(err)
	}
}
