# Expansion after release 0.1

This is a scoped proposal, not a change to PLAN.md or an implementation commitment.
Evidence: PLAN.md (scope, exclusions, C1–C11), PROVENANCE.md, the 19 specs,
Rust root exports and docs/sverif/dod.md (especially D1.24–25 and D5–D7).
The sibling and adjacent entries below are topic proposals from PLAN.md, not a
verified inventory of upstream functions. No upstream code was read or ported.
SKIPPED: pinned upstream documentation, module names/docstrings, Incropera and
original papers are unavailable as local inputs. Network access is forbidden for
this run, so no download was attempted. Upstream completeness and original-source
range verification remain open; no paper locator or upstream name is invented.

## Reading the estimates and sources

All signatures are sketches, generic over `T: Float`; `E` below abbreviates
`Result<Estimate<T>, Error>`, not a proposed public alias. Inputs are dimensionless
unless a row explicitly says otherwise. All candidates retain no_std, no allocation,
libm only, f32/f64, input checks in argument order, flagged extrapolation and checked
range errors. A dimensional/property API needs an explicit owner decision on C2.

Sizes count medium implementation rows, each at most 40 minutes of writing plus
separate test work. `B` means six additional medium rows per function: C, wasm,
Go pure, Go cgo, Python ctypes and pyo3. Split a binding row if it cannot fit;
include declarations, error/range mapping, independent fixture replay and docs.
This budget includes pyo3 even though its presence was unverified in the done bar.
Other existing language surfaces require a separate owner decision and estimate.
Research rows are additional to the core estimates. No binding is free merely
because it wraps an existing function. No new tool or lint checker is required
for the five recommended drafts; current generators need authorized extension rows.

Source codes: `R` = repository formula/spec, MIT OR Apache-2.0 (root licence terms);
`H` = ht 1.2.0 documentation, MIT per PROVENANCE.md, not fetched or independently
licence-checked here; `I` = Incropera et al., Fundamentals of Heat and Mass Transfer,
as published, book for citation only, no text copied. Paper access is not a licence
to redistribute text, tables or measurement data. No candidate imports datasets;
any later table/data import needs its own source terms and owner check first.
O means independent 70-digit mpmath definitions with independently checked S form;
X means matching pinned public upstream calls only; P means identities and limits.
Missing X is reported as unavailable, never replaced by a call to this crate.

## Candidate table

| Id / kind | Name and Rust signature sketch | User reason and its source | Source and licence | Oracle route | Size | Needs / ownership |
|---|---|---|---|---|---|---|
| C1 Convenience | `gnielinski_smooth_nusselt(re: T, pr: T) -> E` | Avoid manually forming Darcy fd; `spec/internal_turbulent.yaml` already pairs Petukhov and Gnielinski. | R; H `turbulent_Gnielinski` named in that spec, MIT | O composed equations; X with independently formed fd; P composition and flags | 1–2 core + B | This crate, BUILD-1; choose combined range precedence and precision. |
| C2 Convenience | `churchill_chu_vertical_plate_grashof_nusselt(gr: T, pr: T) -> E` | Accept Gr and Pr directly, the input form used by the X adapter in `spec/natural_external.yaml`. | R; H `Nu_vertical_plate_Churchill`, MIT | O Ra=Gr Pr; X same inputs; P equal-Ra identity | 1–2 core + B | BUILD-1; overflow policy and derived-ra flag. |
| C3 Convenience | `hausen_graetz_nusselt(gz: T, re: T) -> E` | Accept a computed Graetz number while retaining the Re validity check; `spec/internal_laminar.yaml` factors the formula through Gz. | R; H `laminar_entry_thermal_Hausen`, MIT | O Gz equation; X Re/Pr/D/L adapter; P same Gz and entry limit | 1–2 core + B | BUILD-1; confirm explicit Re is preferable to losing the range check. |
| C4 Convenience | `seban_shimazaki_re_pr_nusselt(re: T, pr: T) -> E` | Save forming Pe and preserve input names; `spec/liquid_metal.yaml` defines Pe=Re Pr. | R; Seban-Shimazaki paper already cited there, citation only | O Pe equation; X unavailable in current spec; P equal-Pe identity | 1–2 core + B | BUILD-1; product overflow/underflow handling; no property lookup. |
| C5 Convenience | `dittus_boelter_reynolds(nu: T, pr: T, heat_flow: HeatFlow) -> E` | Size a required flow from a target Nu; inverse use of `spec/internal_turbulent.yaml`. | R; H forward `turbulent_Dittus_Boelter`, MIT | O analytic inverse; X forward round trip; P monotonicity | 2 core + B | BUILD-1; output-Re flag naming and inverse conditioning. |
| C6 Convenience | `gnielinski_smooth_batch(re: &[T], pr: &[T], out: &mut [Result<Estimate<T>, Error>]) -> Result<(), Error>` | Evaluate parameter sweeps with caller-owned storage; frequent-use hypothesis from scalar API, not measured demand. | R, same equations as C1 | O each item; X sampled items; P scalar parity and empty slices | 2 core + 6–12 bindings | BUILD-1; choose length-mismatch error, alias rules and batch ABI; no allocation. |
| S1 Sibling | `triangular_duct_laminar_nusselt(apex_angle: T) -> E` | Cover a non-rectangular passage; PLAN.md excludes non-circular ducts. | I, citation only; H topic match unverified, MIT if used | O selected published form; X pending matching docs; P geometric limits | 1 research + 2 core + B | BUILD-1; exclusion still holds for triangular ducts; choose wall condition and correlation. |
| S2 Sibling | `annular_duct_laminar_nusselt(diameter_ratio: T, inner_wall_heated: bool) -> E` | Model forced annular flow rather than natural annulus conductivity; PLAN.md non-circular-duct topic. | I, citation only; H topic match unverified | O selected published form; X pending; P circular/narrow-gap limits only after source check | 1–2 research + 2 core + B | BUILD-1; exclusion still holds beyond rectangular ducts; choose wall temperatures/fluxes, other-wall condition and ratio convention. |
| S3 Sibling | `impinging_round_jet_nusselt(re: T, pr: T, h_over_d: T, r_over_d: T) -> E` | Estimate local cooling under a nozzle; PLAN.md explicitly defers impinging jets. | I, citation only; H topic match unverified | O selected correlation; X pending; P source-supported scaling | 2 research + 2 core + B | BUILD-1; deferral still holds; choose single/array jet, local/mean output and geometry limits. |
| A1 Adjacent | `straight_fin_efficiency(ml: T) -> E` | Turn convection h into a fin performance factor; PLAN.md and BUILD-1 name fins. | I, citation only; H adjacent documentation unverified | O selected fin model; X pending; P zero/large-ml limits | 1 research + 1–2 core + B | BUILD-1 later release; fin deferral still holds; choose adiabatic/convective tip and ml normalisation. |
| A2 Adjacent | `nucleate_boiling_nusselt(ja: T, pr: T, pressure_ratio: T) -> E` | Continue thermal design when single-phase heating reaches boiling; PLAN.md and BUILD-1 name boiling. | I, citation only; H adjacent documentation unverified | O only after model selection; X pending; P published limits | 2 research + 2 core + B | BUILD-1 later release; deferral still holds because fluid/surface properties and validation differ; signature provisional, no universal three-group form claimed. |
| A3 Adjacent | `film_condensation_nusselt(gr_film: T, pr_film: T, ja: T) -> E` | Estimate transfer after vapour condenses on a surface; PLAN.md and BUILD-1 name condensation. | I, citation only; H adjacent documentation unverified | O selected film model; X pending; P source-supported scaling | 2 research + 2 core + B | BUILD-1 later release; deferral still holds; choose geometry, latent-heat correction and property locations. |
| A4 Adjacent | `fluid_prandtl(temperature: T, pressure: T) -> Result<T, Error>` | Supply the properties needed to form dimensionless inputs; PLAN.md deliberately makes the caller supply groups. | I topic only; property dataset and its terms not selected | O independent property model; X separately licensed data; P thermodynamic limits after selection | 2 research + 2–4 core + B | Fluid-properties catalog crate, exact shelf id unavailable and owner must assign it; exclusion still holds; needs units, fluid identity and separately approved dependencies/data. |

## Existing extensions and scope boundaries

Do not schedule liquid metals, mixed-convection combination, rough friction factors
or rectangular-duct correlations as new implementations: their specs already say
implemented. PLAN.md gives no individual rationale for these later-list exclusions;
it groups them as later work. That blanket deferral is stale for these specified
forms, but still applies to other geometries and models. Rough heat-transfer
composition is possible with the existing fd input; it needs source-backed range
validation before advertising a new rough-tube model. Entry-mean, extra-cylinder
and heat-flux-plate specs are also present; root re-export absence alone is not
proof that a function is missing. The done bar requires verification before expansion.

C1–C5 have draft specs below this folder. Each preserves the spec field layout;
`fixture` and `validation.test` are planned destinations, not files claimed to exist.
Before implementation, a separately authorized oracle row must generate reference
pairs, measure row tolerances from an independent float mirror, and preserve the
manifest rules. Function rows cannot modify tools, fixtures or tests/common.
Binding and root-export rows also need their own allowed file sets. No new core
dependency, original-source accuracy claim, or tolerance is approved by this document.
Use generated references at rounded f32/f64 inputs; never type fixture values.

Given these docs, when reviewed, then the table has 13 candidates with all required
columns and the five drafts have the same keys as existing specs, status proposed,
and O/X/P plans. Validate structure with a transient Node script (no stored state).
Given the checkout, when the configured local-cache gate runs, then require exit 0
and final line GATE GREEN. The prescribed in-checkout temporary directory made
MATLAB test_pkg reject its package output; retry with a run-local temporary
directory outside the checkout, keeping the cache local. That retry passed
MATLAB; the final XLL Wine harness then failed because its runtime socket
directory is read-only. A further retry with a writable XDG_RUNTIME_DIR still
used that inaccessible directory. No run reached GATE GREEN. All preceding
stages passed; the Wine harness remains environment-blocked. Focused Node
structure/scope checks passed. No gate or source changes were made. Required worker notes are the sole administrative scope
exception outside docs/sverif/; all expansion deliverables stay inside this folder.

## Ranked start order and decisions

1. **C1** — [gnielinski_smooth.yaml](proposed/gnielinski_smooth.yaml): agree range precedence and intermediate precision; no new correlation research.
2. **C2** — [vertical_plate_grashof.yaml](proposed/vertical_plate_grashof.yaml): agree product failure semantics and derived-ra flag; verify Gr convention through pinned docs.
3. **C3** — [hausen_graetz.yaml](proposed/hausen_graetz.yaml): accept the Re argument needed to retain validity information; verify X adapter.
4. **C4** — [seban_shimazaki_re_pr.yaml](proposed/seban_shimazaki_re_pr.yaml): approve product policy and no-X disclosure; confirm actual demand.
5. **C5** — [dittus_boelter_inverse.yaml](proposed/dittus_boelter_inverse.yaml): approve inverse range/conditioning contract and output-Re flag.
6. **A1** — choose the fin tip model, check the textbook and settle BUILD-1 boundary before drafting a formula.
7. **C6** — establish demand and define slice length/ABI contracts before adding a batch surface.
8. **S2** — select annular wall conditions and obtain licensed formula/range evidence.
9. **S1** — select triangular geometry/wall condition and obtain formula/range evidence.
10. **S3** — select jet configuration and local/mean definition before source and range work.
11. **A3** — select condensation geometry and property model before confirming the signature.
12. **A2** — select boiling regime, fluid/surface inputs and data rights before confirming the signature.
13. **A4** — owner assigns the fluid-properties shelf and approves units/data/dependencies; keep outside this crate.
