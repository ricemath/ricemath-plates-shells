package platesshells

import (
	"bytes"
	"os"
	"testing"
)

func TestLicenceFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			b, err := os.ReadFile(name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if len(b) == 0 {
				t.Fatalf("%s: empty", name)
			}
			root := repoFile(t, name)
			if root == nil {
				return
			}
			if !bytes.Equal(b, root) {
				t.Fatalf("%s: differs from the root file", name)
			}
		})
	}
}
