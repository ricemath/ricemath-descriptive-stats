package stats

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-descriptive-stats-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-descriptive-stats-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "data", Reason: "too short"}
	noValue := &NoValueError{Reason: "zero variance"}
	for _, tc := range []struct {
		err, sentinel, other error
		text                 string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input data: too short"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: zero variance"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.sentinel) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New(tc.text)) {
			t.Fatal("wrong sentinel match")
		}
		if tc.err.Error() != tc.text {
			t.Fatalf("unexpected error: %v", tc.err)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("invalid input fields lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("context: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("no value fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name   string
		rows   int
		header string
	}{
		{"samples.tsv", 1320, "sample\tindex\tvalue"},
		{"values.tsv", 3077, "function\tvariant\ta1\ta2\ta3\ta4\ta5\terror\to\to_dec\tscale\tk\tx"},
		{"values_f32.tsv", 3066, "function\tvariant\ta1\ta2\ta3\ta4\ta5\terror\to\to_dec\tscale\tk\tx"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Split(tc.header, "\t")) {
				t.Fatal("incorrect rows or header")
			}
			for i, col := range table.Columns {
				if table.Col(col) != i {
					t.Fatalf("column %s", col)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReadEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		text string
		bad  bool
	}{
		{"# comment\na\tb\nx\ty\n# skipped\nz\t\n", false},
		{"a\tb\nx\n", true},
		{"a\tb\nx\ty\tz\n", true},
		{"# no header\n", true},
		{"", true},
	} {
		if err := os.WriteFile(path, []byte(tc.text), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err != nil) != tc.bad {
			t.Fatalf("Read(%q): %v", tc.text, err)
		}
		if !tc.bad && (len(table.Rows) != 2 || table.Rows[1][1] != "") {
			t.Fatal("empty field or comment mishandled")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("missing file: %v", err)
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field   string
		value   float64
		ok, bad bool
	}{
		{"-", 0, false, false},
		{"nan", math.NaN(), true, false},
		{"inf", math.Inf(1), true, false},
		{"-inf", math.Inf(-1), true, false},
		{"1.25", 1.25, true, false},
		{"-0", math.Copysign(0, -1), true, false},
		{"invalid", 0, false, true},
		{"1e999", 0, false, true},
	} {
		v, ok, err := fixture.Float(tc.field)
		if (err != nil) != tc.bad || ok != tc.ok {
			t.Fatalf("Float(%q): %v %v", tc.field, ok, err)
		}
		if ok && !(math.IsNaN(v) && math.IsNaN(tc.value)) && math.Float64bits(v) != math.Float64bits(tc.value) {
			t.Fatalf("Float(%q): %v", tc.field, v)
		}
	}
	values, err := fixture.Floats("1.25;-2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatalf("Floats: %v %v", values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatalf("missing list: %v %v", values, err)
	}
	for _, field := range []string{"1,invalid", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("invalid list accepted: %q", field)
		}
	}
}
