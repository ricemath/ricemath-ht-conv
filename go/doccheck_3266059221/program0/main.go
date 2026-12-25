package main

import (
	"fmt"

	htconv "ricemath.com/ht-conv"
)

func main() {
	estimate, err := htconv.ConcentricCylindersConductivityRatio(100.0, 0.01, 1.0000000000000002)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("conductivity ratio: %.10g; in range: %t; flag: %s\n", estimate.Value, estimate.InRange(), estimate.OutOfRange)
}