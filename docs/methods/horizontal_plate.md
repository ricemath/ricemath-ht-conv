# Methods: horizontal_plate

Each section says what the function in `src/horizontal_plate.rs` calculates, the steps, the range,
the errors and the source. `ra` is the Rayleigh number based on `L = A/P` (plate area over
perimeter), at the film temperature, dimensionless. Both functions check that `ra` is finite and
not negative (`InvalidInput`, name `ra`), and give `NoValue` when the result is not finite and
greater than 0 (so `ra = 0`). A value outside the range gives a result with the flag `ra`. The
constants are fitted; they are not derived here, and no source with a locator was read for them, so
both functions stay in `docs/missing-citations.txt`.

## horizontal_plate_upper_hot_nusselt

Calculates the mean Nusselt number of a hot surface that faces up (or a cold surface that faces
down): `Nu = 0.54 Ra^(1/4)` for `ra <= 1e7`, `Nu = 0.15 Ra^(1/3)` above. The two forms jump at
`ra = 1e7`. Steps: `0.54 * sqrt(sqrt(ra))`, or `0.15 * cbrt(ra)`. Range: `1e4 <= ra <= 1e11`.
Source: the correlation of McAdams as used by Lloyd and Moran (1974) with `L = A/P`; the paper
was not read (`read: none`). The uncertainty forms treat `ra = 1e7` as a seam with a step.

## horizontal_plate_lower_hot_nusselt

Calculates the mean Nusselt number of a hot surface that faces down (or a cold surface that faces
up): `Nu = 0.27 Ra^(1/4)`. Steps: `0.27 * sqrt(sqrt(ra))`. Range: `1e5 <= ra <= 1e10`. Source:
as above; the paper was not read.
