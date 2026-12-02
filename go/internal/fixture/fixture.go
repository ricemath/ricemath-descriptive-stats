// Package fixture reads the shared, generated tab-separated reference tables.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table holds the header and unparsed fields of a fixture file.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows whose width differs from the header.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Test callers supply trusted fixture paths.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture row %d: got %d fields, want %d", len(table.Rows)+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the column index, or -1 if the name is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number, including nan and signed infinities; a dash is absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture number %q: %w", field, err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, part := range fields {
		v, ok, err := Float(part)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture list item %d is absent", i)
		}
		values[i] = v
	}
	return values, nil
}
