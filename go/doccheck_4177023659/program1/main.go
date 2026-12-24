package main

import (
	"errors"
	"fmt"

	htconv "ricemath.com/ht-conv"
)

func main() {
	_, err := htconv.DittusBoelterNusselt(0.0, 0.7, htconv.HeatFlowToFluid)
	fmt.Printf("invalid input: %t\n", errors.Is(err, htconv.ErrInvalidInput))
	var invalid *htconv.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field: %s; reason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
}