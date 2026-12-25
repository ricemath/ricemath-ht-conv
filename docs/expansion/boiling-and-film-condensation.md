# Boiling and film condensation (Rust, module `phase_change`)

Row HTCONV-BOILING-AND-FILM-CONDENSATION-RS. Later tasks for other languages read the signatures
below. SI units. `T` is `f32` or `f64`. All functions return `Result<Estimate<T>, Error>` except
`zuber_large_plate_constant`, which returns `T`. The functions are not re-exported at the crate
root; use `ricemath_ht_conv::phase_change::...`.

## Type

```rust
pub struct Saturation<T> {
    pub liquid_density: T,        // rl [kg/m3], must exceed vapour_density
    pub vapour_density: T,        // rv [kg/m3]
    pub liquid_viscosity: T,      // ml [Pa s]
    pub liquid_conductivity: T,   // kl [W/(m K)]
    pub liquid_heat_capacity: T,  // cpl [J/(kg K)]
    pub latent_heat: T,           // hfg [J/kg]
    pub surface_tension: T,       // st [N/m]
}
```

## Signatures

```rust
pub fn rohsenow_heat_flux<T: Float>(fluid: &Saturation<T>, g: T, csf: T, n: T, delta_t: T) -> Result<Estimate<T>, Error>
pub fn rohsenow_excess_temperature<T: Float>(fluid: &Saturation<T>, g: T, csf: T, n: T, heat_flux: T) -> Result<Estimate<T>, Error>
pub fn zuber_large_plate_constant<T: Float>() -> T
pub fn zuber_critical_heat_flux<T: Float>(fluid: &Saturation<T>, g: T, constant: T) -> Result<Estimate<T>, Error>
pub fn inclined_plate_gravity<T: Float>(g: T, angle: T) -> Result<Estimate<T>, Error>
pub fn nusselt_film_thickness<T: Float>(fluid: &Saturation<T>, g: T, x: T, delta_t: T) -> Result<Estimate<T>, Error>
pub fn nusselt_film_local_coefficient<T: Float>(fluid: &Saturation<T>, g: T, x: T, delta_t: T) -> Result<Estimate<T>, Error>
pub fn nusselt_film_condensation_plate<T: Float>(fluid: &Saturation<T>, g: T, length: T, delta_t: T) -> Result<Estimate<T>, Error>
pub fn condensate_flow_per_width<T: Float>(mean_coefficient: T, delta_t: T, length: T, latent_heat: T) -> Result<Estimate<T>, Error>
pub fn film_reynolds_number<T: Float>(flow: T, liquid_viscosity: T) -> Result<Estimate<T>, Error>
```

The range flag `film_reynolds_number` is set by `nusselt_film_condensation_plate` and
`film_reynolds_number` when the film Reynolds number is above 30 (waves begin). The inclined
plate is `nusselt_film_condensation_plate` with `g` from `inclined_plate_gravity`. The valid
range of the Rohsenow form is given by its source; the crate flags nothing for it and the error of
`q` can be 100 percent.

## Measured accuracy

The tests compare 95 reference rows (3 fluids) in `f64` and `f32` with
`abs(actual - o) <= k eps abs(o)`; k is 64 for the closed forms, 4096 for the inverse and the
film functions, 4 for the constant. The references come from `tools/oracle/gen_phase_change.py`
(mpmath, 60 digits). The Rohsenow inverse is found with a root finder, and the film equation is
solved with `odefun` (u = d^4, u' = 4K) and quadrature; both agree with the closed forms to
1e-30 in the oracle. The tests also check the scaling laws, the round trip of the inverse, the
4/3 ratio and the flag.

## Left out, with the reason

- `latent_heat_with_subcooling` (`hfg (1 + 0.68 cpl dT/hfg)`): the factor 0.68 comes from a second
  order film analysis that was neither read nor derived here; it is not written from memory.
- `_u`, `_propagate` forms: the macros of `uncertain.rs` take scalar arguments, and these
  functions take a `Saturation` struct (7 properties). A continuation task can add flat wrappers;
  the first-order rule is the derivative of each power law, the functions are smooth.
- `inclined_plate_gravity` has no uncertain form: the cosine goes through `f64`.
- Pages and bindings of other languages: done by row HTCONV-BOILING-AND-FILM-CONDENSATION-C-BINDINGS.
  Languages that have the functions now: C, Python (ctypes and pyo3), C#, Java, Perl, MATLAB and
  Octave, R, Fortran, COBOL, Go, Ada, JavaScript (wasm) and the Excel add-in. JavaScript and the
  Excel add-in lack `zuber_large_plate_constant` (the wasm module calls only functions with
  arguments). The XLL names the functions as not offered, with the reason, on its page;
  `RUST_ONLY_MODULES` of `tools/check_pages.py` is empty.
