package chemprops

import "errors"

// ErrInvalidInput identifies errors caused by invalid arguments.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies errors caused by unrepresentable results.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes the first invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes why valid arguments produced no value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
