package stats

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenseFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenseFilesPresent checks that each license file is in the module folder and not empty.
func TestLicenseFilesPresent(t *testing.T) {
	for _, name := range licenseFiles {
		b, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(b) == 0 {
			t.Errorf("%s: empty", name)
		}
	}
}

// TestLicenseFilesEqualRoot checks that each copy is equal to the root file. It skips outside a clone.
func TestLicenseFilesEqualRoot(t *testing.T) {
	for _, name := range licenseFiles {
		want := repoFile(t, name)
		got, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, want) {
			t.Errorf("%s: differs from the root file", name)
		}
	}
}
