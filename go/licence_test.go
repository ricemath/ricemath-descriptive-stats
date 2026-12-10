package stats

import (
	"bytes"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceFiles {
		b, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(b) == 0 {
			t.Errorf("%s: empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy is equal to the root file. It skips outside a clone.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceFiles {
		want := repoFile(t, name)
		got, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(got, want) {
			t.Errorf("%s: differs from the root file", name)
		}
	}
}
