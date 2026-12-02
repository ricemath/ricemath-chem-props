// Package fixture reads the shared, generated tab-separated test fixtures.
package fixture

import (
	"encoding/csv"
	"fmt"
	"io"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table holds column names and their rows as unparsed fields.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows whose width differs from the header.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	reader := csv.NewReader(strings.NewReader(string(data)))
	reader.Comma, reader.Comment = '\t', '#'
	reader.LazyQuotes = true
	columns, err := reader.Read()
	if err != nil {
		return nil, fmt.Errorf("fixture header: %w", err)
	}
	table := &Table{Columns: columns}
	for {
		row, err := reader.Read()
		if err == io.EOF {
			return table, nil
		}
		if err != nil {
			return nil, fmt.Errorf("fixture row: %w", err)
		}
		table.Rows = append(table.Rows, row)
	}
}

// Col returns the index of name, or -1 when absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number, including nan and signed infinities; '-' means absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; '-' denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		value, ok, err := Float(item)
		if err != nil {
			return nil, fmt.Errorf("fixture list: %w", err)
		}
		if !ok {
			return nil, fmt.Errorf("missing list item %d", i)
		}
		values[i] = value
	}
	return values, nil
}
