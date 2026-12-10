package stats

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of go/, found by walking up from the test folder to the go.mod file.
func repoRoot() (string, bool) {
	dir, err := os.Getwd()
	if err != nil {
		return "", false
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir), true
		}
		next := filepath.Dir(dir)
		if next == dir {
			return "", false
		}
		dir = next
	}
}

// repoMissing fails (RICEMATH_REPO_TESTS=1) or skips the test when rel is not in a clone of the repository.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: missing", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads the file rel, a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	root, ok := repoRoot()
	if !ok {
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

// repoDir opens the folder rel, a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	root, ok := repoRoot()
	if !ok {
		repoMissing(t, rel)
		return nil
	}
	path := filepath.Join(root, filepath.FromSlash(rel))
	if st, err := os.Stat(path); err != nil || !st.IsDir() {
		repoMissing(t, rel)
		return nil
	}
	return os.DirFS(path)
}
