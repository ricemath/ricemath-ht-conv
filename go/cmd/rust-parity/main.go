// Command rust-parity fails on every exact Rust/Go difference, without tolerance.
package main

import (
	"fmt"
	"os"

	"ricemath.com/ht-conv/internal/parity"
)

func main() {
	if len(os.Args) != 2 {
		fmt.Fprintln(os.Stderr, "usage: rust-parity CORPUS")
		os.Exit(2)
	}
	differences, err := parity.Check(os.Args[1], functions())
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	for _, difference := range differences {
		fmt.Println(difference)
	}
	if len(differences) > 0 {
		fmt.Fprintf(os.Stderr, "F1 open: %d exact differences\n", len(differences))
		os.Exit(1)
	}
	fmt.Println("Go exact Rust parity: all cases pass")
}
