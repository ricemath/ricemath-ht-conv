package htconv

import "errors"

var (
	// ErrInvalidInput identifies an input outside the formula's domain.
	ErrInvalidInput = errors.New("invalid input")
	// ErrNoValue identifies valid inputs yielding no finite positive value.
	ErrNoValue = errors.New("no value")
	// ErrOutOfRange identifies an input outside the correlation's validity range.
	ErrOutOfRange = errors.New("out of range")
)

// InvalidInputError names the first invalid input and explains why it is invalid.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError explains why valid inputs gave no finite positive value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// OutOfRangeError names the first input outside the correlation's validity range.
type OutOfRangeError struct{ Name string }

func (e *OutOfRangeError) Error() string {
	return e.Name + " is outside the validity range of the correlation"
}

// Is reports whether target is ErrOutOfRange.
func (e *OutOfRangeError) Is(target error) bool { return target == ErrOutOfRange }
