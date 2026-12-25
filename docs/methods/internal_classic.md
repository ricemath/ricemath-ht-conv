# Methods: internal_classic

Each section says what the function in `src/internal_classic.rs` calculates, with the symbols and units, the steps that the code does, the valid range, the errors, and where the method comes from. Correlations for turbulent flow in tubes. All numbers are dimensionless. A value outside the range gives a result with a range flag, not an error. A section that names a gap is stated also in `docs/bibliography/functions.toml` and `docs/missing-citations.txt`.

## sieder_tate_turbulent_nusselt

Calculates the mean Nusselt number of turbulent flow in a tube with a viscosity correction: `Nu = 0.027 Re^0.8 Pr^(1/3) (mu_b/mu_w)^0.14`. `Re` is the Reynolds number, `Pr` the Prandtl number at the bulk temperature, `viscosity_ratio = mu_b/mu_w` (bulk over wall viscosity); all are dimensionless. Steps: `nu = ((0.027 * powf(re, 0.8)) * cbrt(pr)) * powf(viscosity_ratio, 0.14)`. Range: `re >= 1e4`, `0.7 <= pr <= 16700`; `viscosity_ratio` has no range check. Errors: `InvalidInput` when an argument is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: the book gives the Sieder-Tate form with the constant 0.023 (eq. (7.40), p. 368); the crate has 0.027. The code decides, and the function stays in the gap list for that difference. The paper (Sieder and Tate, 1936) was not read.

## colburn_nusselt

Calculates the mean Nusselt number of fully developed turbulent flow in a smooth tube: `Nu = 0.023 Re^0.8 Pr^(1/3)` (Colburn form). `Re` and `Pr` are dimensionless. Steps: `(0.023 * powf(re, 0.8)) * cbrt(pr)`. Range: `re >= 1e4`, `0.7 <= pr <= 160`. Errors: `InvalidInput` when `re` or `pr` is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Source: Lienhard and Lienhard (2024), eq. (7.39a), p. 368, read directly; the constant is the same as in the crate.

## petukhov_nusselt

Calculates the mean Nusselt number of turbulent flow in a smooth tube from the Darcy friction factor: `Nu = (f/8) Re Pr / (1.07 + 12.7 sqrt(f/8) (Pr^(2/3) - 1))`. `fd` is the Darcy friction factor `f` (dimensionless). Steps: `f8 = fd / 8`; `pr23m1 = expm1(2/3 * ln(pr))`; `den = 1.07 + (12.7 * sqrt(f8)) * pr23m1`; `nu = ((f8 * re) * pr) / den` when `den > 0`, else not a number (then `NoValue`). Range: `1e4 <= re <= 5e6`, `0.5 <= pr <= 2000`; `fd` has no range check. Errors: `InvalidInput` when an argument is not finite and greater than 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read for this form.

## seban_shimazaki_nusselt

Calculates the mean Nusselt number of liquid metals in a tube at constant wall temperature: `Nu = 5.0 + 0.025 Pe^0.8`. `Pe = Re Pr` is the Peclet number (dimensionless). Steps: `5.0 + 0.025 * powf(pe, 0.8)`. Range: `100 <= pe <= 1e4`. Errors: `InvalidInput` when `pe` is not finite and at least 0; `NoValue` when the result is not finite and greater than 0. Source: Seban and Shimazaki (1951) as eq. (7.54), p. 377 of Lienhard and Lienhard (2024); the book was read, the paper was not. The constants are the same as in the crate.

## skupinski_nusselt

Calculates the mean Nusselt number of liquid metals in a tube at uniform heat flux: `Nu = 4.82 + 0.0185 Pe^0.827`. `Pe = Re Pr` is the Peclet number (dimensionless). Steps: `4.82 + 0.0185 * powf(pe, 0.827)`. Range: `100 <= pe <= 1e4`. Errors: `InvalidInput` when `pe` is not finite and at least 0; `NoValue` when the result is not finite and greater than 0. Source: Skupinski, Tortel and Vautrey (1965) as eq. (7.55), p. 378 of Lienhard and Lienhard (2024); the book was read, the paper was not. The constants are the same as in the crate.

## lyon_nusselt

Calculates the mean Nusselt number of liquid metals in a tube at uniform heat flux: `Nu = 7.0 + 0.025 Pe^0.8`. `Pe = Re Pr` is the Peclet number (dimensionless). Steps: `7.0 + 0.025 * powf(pe, 0.8)`. Range: `100 <= pe <= 1e4`. Errors: `InvalidInput` when `pe` is not finite and at least 0; `NoValue` when the result is not finite and greater than 0. Gap: no source with a locator was read for the constants 7.0 and 0.025.
