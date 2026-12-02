package htconv

import "strconv"

// HeatFlow selects the dimensionless Dittus-Boelter Prandtl exponent by heat
// direction. It has no unit and does not itself return errors.
type HeatFlow int

const (
	// HeatFlowToFluid selects Pr^0.4 for a wall heating the fluid; no unit or error.
	HeatFlowToFluid HeatFlow = iota
	// HeatFlowFromFluid selects Pr^0.3 for a wall cooling the fluid; no unit or error.
	HeatFlowFromFluid
)

// String returns the fixture spelling, or HeatFlow(n) for an unknown value;
// it applies no formula, has no unit, and returns no error.
func (h HeatFlow) String() string {
	switch h {
	case HeatFlowToFluid:
		return "to_fluid"
	case HeatFlowFromFluid:
		return "from_fluid"
	default:
		return "HeatFlow(" + strconv.Itoa(int(h)) + ")"
	}
}

// TubeLayout selects the tube-bank correlation geometry; it applies no formula,
// has no unit, and does not itself return errors.
type TubeLayout int

const (
	// TubeLayoutAligned places tubes directly behind preceding tubes; no unit or error.
	TubeLayoutAligned TubeLayout = iota
	// TubeLayoutStaggered offsets each row by half the transverse pitch; no unit or error.
	TubeLayoutStaggered
)

// String returns the fixture spelling, or TubeLayout(n) for an unknown value;
// it applies no formula, has no unit, and returns no error.
func (l TubeLayout) String() string {
	switch l {
	case TubeLayoutAligned:
		return "aligned"
	case TubeLayoutStaggered:
		return "staggered"
	default:
		return "TubeLayout(" + strconv.Itoa(int(l)) + ")"
	}
}
