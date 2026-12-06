// Package fixture reads the tab separated fixture files of tests/fixtures/.
package fixture

import (
	"bufio"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Table is a fixture file: the column names and the rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a fixture file. Lines that start with # are skipped, the first other line holds
// the column names, and every row must have as many fields as there are columns.
func Read(path string) (table *Table, err error) {
	f, err := os.Open(filepath.Clean(path))
	if err != nil {
		return nil, fmt.Errorf("fixture: %w", err)
	}
	defer func() {
		if closeErr := f.Close(); closeErr != nil && err == nil {
			table = nil
			err = fmt.Errorf("fixture: %w", closeErr)
		}
	}()

	t := &Table{}
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 0, 1<<20), 1<<26)
	line := 0
	for sc.Scan() {
		line++
		text := strings.TrimRight(sc.Text(), "\r")
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if t.Columns == nil {
			t.Columns = fields
			continue
		}
		if len(fields) != len(t.Columns) {
			return nil, fmt.Errorf("fixture: %s line %d: %d fields, want %d", path, line, len(fields), len(t.Columns))
		}
		t.Rows = append(t.Rows, fields)
	}
	if err := sc.Err(); err != nil {
		return nil, fmt.Errorf("fixture: %w", err)
	}
	return t, nil
}

// Col gives the index of the column name, or -1 if absent.
func (t *Table) Col(name string) int {
	for i, c := range t.Columns {
		if c == name {
			return i
		}
	}
	return -1
}

// Float parses a field. "-" gives ok false; nan, inf and -inf parse.
func Float(field string) (v float64, ok bool, err error) {
	switch field {
	case "-":
		return 0, false, nil
	case "nan":
		return math.NaN(), true, nil
	case "inf":
		return math.Inf(1), true, nil
	case "-inf":
		return math.Inf(-1), true, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture: %w", err)
	}
	return v, true, nil
}

// Floats parses a list field split at sep. "-" gives no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" || field == "" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	out := make([]float64, 0, len(parts))
	for _, p := range parts {
		v, ok, err := Float(strings.TrimSpace(p))
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture: no value in list %q", field)
		}
		out = append(out, v)
	}
	return out, nil
}
