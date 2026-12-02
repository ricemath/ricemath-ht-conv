import { readFileSync } from "node:fs";
import { load, HEAT_FLOW, TUBE_LAYOUT, HtconvError } from "./htconv.js";

const { f64, f32 } = await load(readFileSync(process.argv[2]));

// Match C %g precision, trailing zeros, and exponent spelling.
function format(value, precision = 15) {
    const rounded = value.toPrecision(precision);
    const exponent = Number(Number(rounded).toExponential().split("e")[1]);
    const text = exponent < -4 || exponent >= precision
        ? Number(rounded).toExponential(precision - 1)
        : Number(rounded).toFixed(precision - 1 - exponent);
    const [mantissa, power] = text.split("e");
    const digits = mantissa.includes(".") ? mantissa.replace(/0+$/, "").replace(/\.$/, "") : mantissa;
    return power === undefined ? digits : `${digits}e${power[0]}${power.slice(1).padStart(2, "0")}`;
}

function show(name, estimate, precision = 15) {
    console.log(`${name} ${format(estimate.value, precision)} ${Number(estimate.outOfRange !== null)}${estimate.outOfRange === "re" ? " re" : ""}`);
}

show("dittus_boelter_to_fluid", f64.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID));
show("dittus_boelter_from_fluid", f64.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.FROM_FLUID));
show("gnielinski", f64.gnielinskiNusselt(1e4, 7, f64.petukhovFrictionFactor(1e4).value));
show("churchill_bernstein", f64.churchillBernsteinCylinderNusselt(1e4, 0.7));
show("zukauskas_tube_bank", f64.zukauskasTubeBankNusselt(TUBE_LAYOUT.STAGGERED, 1e4, 0.7, 0.7, 1));
show("colburn_extrapolation", f64.colburnNusselt(1e3, 0.7));
show("dittus_boelter_f32", f32.dittusBoelterNusselt(1e5, 0.7, HEAT_FLOW.TO_FLUID), 6);
try {
    f64.colburnNusselt(-1, 0.7);
} catch (error) {
    if (!(error instanceof HtconvError)) throw error;
    console.log(`colburn_error ${error.status} ${error.kind} ${error.kindName} ${error.input}`);
}
