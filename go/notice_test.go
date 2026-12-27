package platesshells

import (
	"bytes"
	"os"
	"testing"
)

// TestNoticeMatchesRoot checks that the NOTICE copy in go/ equals the root NOTICE file.
// The copy alone (no root file beside it) skips the comparison.
func TestNoticeMatchesRoot(t *testing.T) {
	root, err := os.ReadFile("../NOTICE")
	if err != nil {
		t.Skip("root NOTICE is not beside go/: " + err.Error())
	}
	copied, err := os.ReadFile("NOTICE")
	if err != nil {
		t.Fatalf("go/NOTICE is missing: %v", err)
	}
	if !bytes.Equal(root, copied) {
		t.Fatal("go/NOTICE differs from the root NOTICE; copy the root file over it")
	}
}
