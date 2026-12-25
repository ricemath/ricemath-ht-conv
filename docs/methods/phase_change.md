# Methods: phase_change

Each section says what the function in `src/phase_change.rs` calculates, the steps, the range, the
errors and the source. Units are SI: `rl`, `rv` densities `[kg/m^3]`, `ml` liquid viscosity
`[Pa s]`, `kl` conductivity `[W/(m K)]`, `cpl` heat capacity `[J/(kg K)]`, `hfg` latent heat `[J/kg]`,
`st` surface tension `[N/m]`, `g` gravity `[m/s^2]`, `dT = |Tw - Tsat|` `[K]`. They are the fields of
`Saturation`. Every function checks that each argument is finite and greater than 0 in the order of
the arguments (`InvalidInput` with its name) and that `rl > rv` (name `liquid_density`), and gives
`NoValue` for a result that cannot be represented.

## rohsenow_heat_flux

Calculates the nucleate boiling heat flux `q = ml hfg sqrt(g (rl - rv)/st) (cpl dT/(Csf hfg Prl^n))^3`
`[W/m^2]`, `Prl = cpl ml/kl`; the caller gives `Csf` and `n`. Steps: `factor = ml hfg sqrt(g drho/st)`,
`scale = cpl/(Csf hfg Prl^n)`, `x = scale dT`, `factor x x x`. No range flag; the error can be 100
percent in `q`. Gap: the book (eq. (9.4), p. 482) has the exponent 0.33 on the flux side; the crate
cubes the temperature term (exponent 3 instead of 1/0.33). The code decides, and the function stays
in the gap list.

## rohsenow_excess_temperature

The inverse: `dT = cbrt(q/factor)/scale`, with `factor` and `scale` as above and `q > 0`. Gap: the
book has 0.33; the crate takes the exact cube root. The code decides, and the function stays in the
gap list.

## zuber_large_plate_constant

Returns the constant `pi/24 = 0.1309` of the critical heat flux of a large flat plate, in the type
of the caller (`from_f64(PI/24)`); it cannot fail. Source: Lienhard and Lienhard (2024), p. 495,
read directly; the book gives 0.131 in eq. (9.12), a rounding of the same value.

## zuber_critical_heat_flux

Calculates `q = C hfg sqrt(rv) (st g (rl - rv))^(1/4)` `[W/m^2]`; the caller gives `C`
(dimensionless, `> 0`). Steps: `root = sqrt(sqrt(st g drho))`, `C hfg sqrt(rv) root`. Only the
densities, `hfg` and `st` of the fluid are checked. No range flag. Source: eq. (9.12), p. 495 of
Lienhard and Lienhard (2024), read directly.

## inclined_plate_gravity

Calculates `g cos(angle)`, the gravity along a plate inclined from the vertical. `g > 0`, `angle`
in radians in `[0, pi/2)`; the cosine is computed in `f64` with `libm`; a cosine of 1e-12 or less
gives `InvalidInput` (name `angle`). Definition; no range flag.

## nusselt_film_thickness

Calculates the thickness `d = (4 ml kl dT x/(g rl (rl - rv) hfg))^(1/4)` `[m]` of the laminar
condensate film at the distance `x` `[m]` from the top. Derivation (module text): the weight of the
film balances the shear, `G = g rl (rl - rv) d^3/(3 ml)` per metre of width; the heat balance
`dG/dx = kl dT/(hfg d)` integrates to `d^4`. Steps: `scale = 4 ml kl dT/(g rl drho hfg)`,
`sqrt(sqrt(scale x))`. Source: eq. (8.56), p. 445 of Lienhard and Lienhard (2024), read directly.

## nusselt_film_local_coefficient

Calculates `h = kl/d` `[W/(m^2 K)]` at `x`, with `d` from `nusselt_film_thickness`; it is infinite at
`x = 0`, so `x > 0`. Source: eq. (8.57), p. 445 of the book, read directly.

## nusselt_film_condensation_plate

Calculates the mean coefficient over the length `L`: `(4/3) h(L) = 0.9428 (g rl drho hfg
kl^3/(ml L dT))^(1/4)`. Steps: `h_end = kl/sqrt(sqrt(scale L))`, `h_mean = (4/3) h_end`; then
`flow = h_mean dT L/hfg` and `Re = 4 flow/ml`. Range: flag `film_reynolds_number` when `Re > 30`
(waves begin, the result is low). Source: eq. (8.62a), p. 448 of the book, read directly.

## condensate_flow_per_width

Calculates the condensate flow per metre of width `G = h dT L/hfg` `[kg/(s m)]`: the heat flow per
width `h dT L` divided by the latent heat. Definition by the heat balance. No range flag.

## film_reynolds_number

Calculates `Re = 4 G/ml` of the film, with `G` the flow per metre of width and `ml` the viscosity.
Definition. The flag `film_reynolds_number` is set above 30.
