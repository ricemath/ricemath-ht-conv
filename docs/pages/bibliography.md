# Bibliography

21 of 199 public functions have a complete source and method record. The others are listed with a reason in [docs/missing-citations.txt](https://github.com/ricemath/ricemath-ht-conv/blob/main/docs/missing-citations.txt). A work is shown as read only when its locator in the register was read.

Written by `tools/bibliography.py --write`. Do not edit by hand.

## churchill1973b

Churchill and Ozoe (1973), Correlations for Laminar Forced Convection in Flow Over an Isothermal Flat Plate and in Developing and Fully Developed Flow in an Isothermal Tube, Journal of Heat Transfer, 95(3), pages 416-419.

- DOI: 10.1115/1.3450078
- Publication data checked: Crossref register, 2026-12-25
- Read state: taken from another work; this work was not read.
- Functions that use it: `churchill_ozoe_flat_plate_local_nusselt`: eq. (6.63), p. 308 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).

## churchill1973c

Churchill and Ozoe (1973), Correlations for Laminar Forced Convection with Uniform Heating in Flow over a Plate and in Developing and Fully Developed Flow in a Tube, Journal of Heat Transfer, 95(1), pages 78-84.

- DOI: 10.1115/1.3450009
- Publication data checked: Crossref register, 2026-12-25
- Read state: nobody read it; the register has no locator.
- Functions that use it: `churchill_ozoe_heat_flux_local_nusselt`: missing (not read).

## dittus1985

Dittus and Boelter (1985), Heat transfer in automobile radiators of the tubular type, International Communications in Heat and Mass Transfer, 12(1), pages 3-22.

- DOI: 10.1016/0735-1933(85)90003-x
- Publication data checked: Crossref register, 2026-12-25 (the spec cites the original of 1930; this is the reprint)
- Read state: nobody read it; the register has no locator.
- Functions that use it: `dittus_boelter_nusselt`: missing (not read).

## gnielinski1976

Gnielinski (1976), New equations for heat and mass transfer in turbulent pipe and channel flow.

- Publication data checked: no (the data are those of spec/internal_turbulent.yaml)
- Read state: taken from another work; this work was not read.
- Functions that use it: `gnielinski_nusselt`: eq. (7.41), p. 369 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).

## lienhard2024

Lienhard and Lienhard (2024), A Heat Transfer Textbook, 6th edition, Phlogiston Press.

- URL: https://ahtt.mit.edu/
- Publication data checked: book read directly on 2026-12-25 (free book)
- Read state: read directly.
- Functions that use it: `churchill_ozoe_flat_plate_local_nusselt`: eq. (6.63), p. 308 (read directly); `colebrook_friction_factor`: missing (not read); `flat_plate_laminar_average_nusselt`: eq. (6.68), p. 309 (read directly); `flat_plate_laminar_heat_flux_local_nusselt`: eq. (6.71) (read directly); `flat_plate_laminar_local_nusselt`: eq. (6.58), p. 306 (read directly); `flat_plate_mixed_average_nusselt`: missing (not read); `flat_plate_turbulent_heat_flux_local_nusselt`: missing (not read); `flat_plate_turbulent_local_nusselt`: eq. (6.112), p. 326 (read directly); `gnielinski_nusselt`: eq. (7.41), p. 369 (read directly); `haaland_friction_factor`: eq. (7.50), p. 373 (read directly); `petukhov_friction_factor`: eq. (7.42), p. 369 (read directly); `swamee_jain_friction_factor`: missing (not read); `unheated_start_laminar_factor`: eq. (6.64), p. 308 (read directly); `unheated_start_turbulent_factor`: missing (not read).

## petukhov1970

Petukhov (1970), Heat transfer and friction in turbulent pipe flow with variable physical properties.

- Publication data checked: no (the data are those of spec/internal_turbulent.yaml)
- Read state: taken from another work; this work was not read.
- Functions that use it: `petukhov_friction_factor`: eq. (7.42), p. 369 of lienhard2024 (taken from Lienhard and Lienhard (2024); the work itself was not read).
