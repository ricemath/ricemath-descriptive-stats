package stats

import "errors"

// ErrInvalidInput identifies an invalid argument.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs for which no finite result exists.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes an invalid argument and why it is invalid.
type InvalidInputError struct{ Name, Reason string }

// Error matches the Rust InvalidInput display text.
func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (*InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes why valid inputs have no finite result.
type NoValueError struct{ Reason string }

// Error matches the Rust NoValue display text.
func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (*NoValueError) Is(target error) bool { return target == ErrNoValue }
