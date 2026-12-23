# X17: fin efficiency (straight, annular, pin)

Implemented in Rust. No requested function is left out. C, Java, Python (ctypes and pyo3), Perl, MATLAB/Octave, R, Fortran, COBOL, the Excel XLL, WebAssembly/JavaScript and the Excel add-in now bind all eight functions. Go and Ada provide native ports of all eight.

## Signatures

```rust
pub fn straight_fin_efficiency_adiabatic_tip<T: Float>(ml: T) -> Result<Estimate<T>, Error>;
pub fn straight_fin_efficiency_convective_tip<T: Float>(     ml: T,     tip_parameter: T, ) -> Result<Estimate<T>, Error>;
pub fn pin_fin_efficiency_adiabatic_tip<T: Float>(ml: T) -> Result<Estimate<T>, Error>;
pub fn pin_fin_efficiency_convective_tip<T: Float>(     ml: T,     tip_parameter: T, ) -> Result<Estimate<T>, Error>;
pub fn corrected_fin_length<T: Float>(     length: T,     area_over_perimeter: T, ) -> Result<Estimate<T>, Error>;
pub fn overall_surface_efficiency<T: Float>(     fin_efficiency: T,     fin_area: T,     total_area: T, ) -> Result<Estimate<T>, Error>;
pub fn annular_fin_efficiency_adiabatic_tip<T: Float>(     inner_mr: T,     outer_mr: T, ) -> Result<Estimate<T>, Error>;
pub fn annular_fin_efficiency_convective_tip<T: Float>(     inner_mr: T,     outer_mr: T,     tip_parameter: T, ) -> Result<Estimate<T>, Error>;
```

Every function is exported at the crate root and in `fin`. All use the sealed Float trait (`f32` and `f64`) and return `Result<Estimate<T>, Error>`.

## Normalization and units

Straight/pin inputs: `ml=m L`, `tip_parameter=h_tip/(m k)`, with `m=sqrt(h P/(k A))`; pin `P/A=4/diameter`, wide straight fin `P/A=2/thickness`. Annular inputs: `inner_mr=m r_inner`, `outer_mr=m r_outer`, with `m=sqrt(2 h/(k thickness))` and the same tip parameter. Radii and thickness use m, h uses W/(m² K), and k uses W/(m K); the API inputs are dimensionless. Convective efficiencies include tip area weighted by h_tip; when h_tip=h this is the usual efficiency relative to total fin area. Adiabatic tips exclude tip area. Zero length gives 1 for both tip models. The corrected-length helper accepts any consistent length unit and adds A_tip/P (thickness/2 or diameter/4). Surface areas must share a unit; total includes exposed base and all fin area. The surface helper assumes equal film coefficients and permits zero efficiency.

## Methods and validation

Module docs derive the energy balance, area normalization and every coefficient. No source text was read and no fitted constant is used. The private scaled Bessel module uses power series, derived asymptotic coefficients and backwards Taylor continuation. Short annuli use a local Taylor solution to avoid cancellation. The annular calculation uses f64 internally, rounding the final result to Float.

`gen_fin.py` computes 60-digit closed forms and checks independent numerical Taylor shooting of both Cartesian and radial boundary-value problems. `gen_bessel_mod.py` uses 80-digit mpmath special functions. Reference TSVs carry versions, generation date, precision and bounds. Tests replay both float types, check the Wronskian, zero length, short annuli, extreme arguments and invalid inputs. Bessel reference tolerance is 2e-12; annular tolerance is 2e-11 in f64 and 4e-6 in f32. Unrepresentable numerical results return NoValue.