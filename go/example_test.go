package htconv_test

import (
	"errors"
	"fmt"

	htconv "github.com/ricemath/ricemath-ht-conv-rust/go"
)

func ExampleConcentricCylindersConductivityRatio() {
	// docs:start
	estimate, err := htconv.ConcentricCylindersConductivityRatio(100.0, 0.01, 1.0000000000000002)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("conductivity ratio: %.10g; in range: %t; flag: %s\n", estimate.Value, estimate.InRange(), estimate.OutOfRange)
	// docs:end

	// Output:
	// conductivity ratio: 3.44887794e-05; in range: false; flag: ra
}

func ExampleHollandsHorizontalEnclosureNusselt() {
	estimate, err := htconv.HollandsHorizontalEnclosureNusselt(0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Hollands Nu: %.10g; in range: %t\n", estimate.Value, estimate.InRange())
	// Output:
	// Hollands Nu: 1; in range: true
}

func ExampleHorizontalPlateUpperHotNusselt() {
	estimate, err := htconv.HorizontalPlateUpperHotNusselt(1.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("upper hot plate Nu: %.10g; flag: %s\n", estimate.Value, estimate.OutOfRange)
	// Output:
	// upper hot plate Nu: 0.54; flag: ra
}

func ExampleDittusBoelterNusselt() {
	estimate, err := htconv.DittusBoelterNusselt(1.0, 0.001, htconv.HeatFlowToFluid)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("Dittus-Boelter Nu: %.10g; flag: %s\n", estimate.Value, estimate.OutOfRange)
	// Output:
	// Dittus-Boelter Nu: 0.001451201892; flag: re
}

func Example_errors() {
	// docs:start
	_, err := htconv.DittusBoelterNusselt(0.0, 0.7, htconv.HeatFlowToFluid)
	fmt.Printf("invalid input: %t\n", errors.Is(err, htconv.ErrInvalidInput))
	var invalid *htconv.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field: %s; reason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// field: re; reason: must be finite and greater than 0
	// error: invalid input re: must be finite and greater than 0
}
