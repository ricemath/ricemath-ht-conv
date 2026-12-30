# Release notes

- CI: the GitHub check runs with corrected tool versions.
- Docs: pages for Kotlin, PHP, Swift and Visual Basic say that the package is in preparation; the Languages line links them, and `tools/gate.sh` has a step for each.
- C library: the shared library names itself (`libricemath_ht_conv_capi.so` on Linux, `@rpath/libricemath_ht_conv_capi.dylib` on macOS), so a program finds it where it is installed, not in the build folder. No function changes.
- Licences: NOTICE ends with the licence texts of the crates that the compiled packages contain (`tools/third_party_notices.py --write`; the gate runs `--check`). libm is MIT only, and NOTICE says so. The wheel carries LICENSE-MIT, LICENSE-APACHE and NOTICE in its licences directory, and the gate compares them with the root files. No library function changes.
- Ada: the gate now runs `gnatcheck` (it adds `$HOME/.local/opt/gnatcheck/gate-bin` to PATH, gives the rules file with a full path and prints the findings of `gnatcheck.out`); `ada/gnatcheck.rules` has the four rule names the tool knows, and `Evaluate` and `Annular_U` are divided into helpers (complexity 20 or less). No result changes.
- Tests: `tests/bibliography/` (it runs `tools/bibliography.py`, which the package does not hold) is left out of the package, as the other repository tests are. The gate's package step fails when it finds that test in the package. `archive_scripts_pack_reproducibly` runs on Linux only, because the workflow runs its own scripts on each system. No library function changes.
- Tests: the package (`cargo package`) leaves out the tests that read files outside it or start python3, node, git or a compiler (they stay in `tools/gate.sh`); `tools/gate.sh` and `release-ci.yml` (native, Alpine, emulated) run `cargo test` in the unpacked package. No library function changes.
- Rust API (for release 0.2.0; the package version does not change): `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` are now the shared types of `ricemath_core::measured`, used by the other ricemath libraries. They are exported at the same paths. `Fraction` is exported too, so `Measured::from_fraction` is usable. `Measured::new` gives the shared `num_core::measured::UncertainError`; `From` changes it into the `UncertainError` of this library with the same texts. The fields of `Measured` are read with `value()` and `std_dev()`. No result, warning or error text of a `_u` function changes.
- Docs: every public function in `src/` states its `Precision:` (caller type, or f64 with one rounding), PLAN.md lists what is in 0.1, added later and still absent, and `tests/sverif.rs` checks the paragraphs. No result changes.
- Ada: `Measured` forms of `Popiel_Churchill_Vertical_Cylinder_Nusselt` and `Kuehn_Goldstein_Horizontal_Cylinder_Nusselt` (central differences), and the replay check `ada/tests/natural_replay_check.adb` for the four natural-convection functions. The plain calls do not change.
- Ada: the docs of `Mixed_Convection_Nusselt`, `Richardson_Number`, `Popiel_Churchill_Vertical_Cylinder_Nusselt` and `Kuehn_Goldstein_Horizontal_Cylinder_Nusselt` are in `docs/ada.md`, and they leave its "Not in this language" list. Their `Measured` (uncertainty) forms are in `ada/src/ricemath_ht_conv-natural_external.ads`, and `ada/tests/uncertain_seam_tests.adb` replays them.
- Sources: AGENTS.md section 1 now has the owner decision of 2026-12-25 on sources. Standards are not read or used. `vdi_laminar_mean_nusselt_t` (and its `_u` and `_propagate` forms) stays in the gap list: only a paid standard. No result changes.
- Tests: `cargo test` passes on a computer that has only Rust. A test that needs `cc`, `c++`, `git`, `python3` or `gnatmake` prints a `SKIP` line when the program is missing; the gate sets `RICEMATH_REPO_TESTS=1`, so there a missing program is an error. No library function changes.
- Ada: 3 more `Measured` forms: `Shah_Entry_Mean_Nusselt_T`, `Zukauskas_Cylinder_Nusselt` and `Zukauskas_Tube_Bank_Nusselt`. They join the forms near a seam: the larger Std_Dev plus the step is used, the Note is `near_limit: <input>`, and a step of more than 1 % of the Std_Dev gives `No_Value`. All 31 listed Ada functions have a `Measured` form now. The new replay test is `ada/tests/uncertain_seam_tests.adb`.
- Ada: 6 more `Measured` forms (both annular fin efficiencies, Catton, Colebrook, Hollands and the upper-hot horizontal plate). Three task functions are still open: Shah entry mean, and the Zukauskas cylinder and tube bank.
- Ada: `Measured` forms of `Whitaker_Sphere_Nusselt`, `Fand_Cylinder_Nusselt`, `Perkins_Leppert_Cylinder_Nusselt`, `Hausen_Nusselt` and `Horizontal_Plate_Lower_Hot_Nusselt`, with replay tests from `tests/data/uncertain_reference.tsv`. 31 forms are still open (see `tools/check_ada_uncertain_coverage.py`).
- Ada: 17 more `Measured` forms (Churchill-Bernstein, Sanitjai-Goldstein, the concentric cylinder and sphere ratios, four Churchill natural convection forms, Sieder-Tate laminar, VDI laminar, two Shah-London forms, Globe-Dropkin, MacGregor-Emery, mixed flat plate and two Churchill-Ozoe forms). Nine task functions are still open because their forms need seam handling: both annular fin forms, Catton, Colebrook, Hollands, upper-hot horizontal plate, Shah entry, and the Zukauskas cylinder and tube bank.
- Fortran and MATLAB have `zuber_large_plate_constant`. The Excel XLL has the nine boiling and film condensation functions that take arguments (`ROHSENOW_HEAT_FLUX` and 8 more); the constant is not in the XLL (no argument). A coverage check (`tools/check_binding_coverage.py`) fails when Fortran, MATLAB or the XLL lacks a C function. Ada still lacks `Measured` forms for 31 functions and 4 plain functions (see the commit message).
- Boiling and film condensation in Go, Ada, JavaScript (wasm) and the Excel add-in; `zuber_large_plate_constant` is not in JavaScript and Excel, and the XLL does not offer the functions.
- Ada: the user page `docs/ada.md` names the 61 functions that have a `Measured` form and shows a plain call and a call with an uncertainty with their results. `docs/uncertainty-scope.md` has an Ada section with the same coverage. The plain calls do not change.
- Boiling and film condensation (Rohsenow, Zuber, Nusselt film) in C, Python, C#, Java, Perl, MATLAB/Octave, R, Fortran and COBOL; Go, JavaScript, Ada and Excel name them as not offered.
- Ada: the flat-plate package has Measured overloads for the laminar local, laminar average, turbulent local and both heat-flux power-law forms, and for the two unheated-start factors. The plain calls do not change.
- Python: the wheels workflow builds a source package (no built C library; the pyo3 module holds the C exports) and wheels for free-threaded Python 3.14t, as `extra-` artifacts. The wheels on PyPI do not change.
- C#: every in-scope method has an overload with the same name that takes `Measured` inputs and returns `UncertainEstimate` (value, std_dev, gradient, warnings), and a `Propagate` method with spans and a correlation matrix. The plain calls do not change.
- Documentation: a guide page "Numbers with an uncertainty" with a worked example, how a warning looks and what to do when an output is unavailable. Each function in the function list names its uncertain form. The plain calls do not change.
- Rust: new module `phase_change` with Rohsenow nucleate boiling and its inverse, the Zuber critical heat flux and Nusselt laminar film condensation on a plate (no `_u` forms yet). The present functions do not change.
- Excel: a `_U` twin for every add-in function and every XLL function that has a real number input (61 each; `ZUKAUSKAS_ROW_CORRECTION` has none). Arguments: the inputs, then one standard deviation for each. Result: a row of value, std_dev and note. The plain functions do not change.
- MATLAB and Octave: every function accepts scalar structs with `value` and `std_dev` mixed with numbers and returns `value`, `std_dev`, `gradient`, `warnings` and `unavailable`. Plain number calls do not change.
- R: the in-scope functions accept uncertain S3 objects (class with `nominal()` and `std_dev()` accessors, optional `covariance()`) mixed with plain numbers. The result value is the nominal result plus the gradient terms, so later arithmetic keeps correlations. `near_limit` warnings have the class `htconv_near_limit`. Plain calls do not change.
- COBOL: copybooks `HTCONV-U.cpy` and `htconv_u_proc.cpy` with a `-U` paragraph for every in-scope function, and an example with note access. The plain calls do not change.
- JavaScript and WebAssembly: every function accepts `{ value, stdDev }` records mixed with numbers and returns `value`, `stdDev` and `gradient`. Plain number calls do not change.
- Add all eight fin APIs to C, Java, Python, Perl, MATLAB/Octave, R, Fortran, COBOL and the Excel XLL.
- Ada: `Measured` overloads with a gradient and a `Note` for the six `Internal_Classic` functions (more to follow). The plain calls do not change.
- Go: `U` and `Propagate` forms for every in-scope function, with standard deviations and a correlation matrix. The plain calls do not change.
- Rust: `_u` and `_propagate` forms for the fin (corrected length, overall surface, annular), flat plate and horizontal plate functions. The plain calls do not change.
- Rust: `_u` and `_propagate` forms for the internal tube-flow functions (classic, laminar, turbulent). The plain calls do not change.
- C: optional header `ricemath_ht_conv_uncertain_calls.h` with `rm_ht_conv_<name>_u`, `_f32_u`, `_propagate` and `_f32_propagate` for every in-scope C function. The plain calls do not change.


This file lists what is new for a user in each release.


- Added all eight fin functions to Go, Ada, WebAssembly/JavaScript and the Excel add-in.
## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new batch functions `flat_plate_laminar_local_nusselt_batch`, `petukhov_nusselt_batch` and `richardson_number_batch`. Each one computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- Rust: if a slice has the wrong length, a batch call gives `BatchError` and writes nothing. `batch_kernel` gives the name of the code that the batch functions use.
- Python: `pyrmathhtconv` 0.1.2 has no change to its functions or their results.

## Unreleased

<!-- parts -->
- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests, not for each push of a `task/...` branch; the task branches keep their gate on the local computers before the merge.

- C: the release has archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 on Linux and Windows; the normal archives stay baseline.

- Python: 19 more functions with the C names, each in the f64 and `_f32` forms and with uncertain inputs: the heat flux plate forms and the unheated start factors, the Fand, Perkins-Leppert and Sanitjai-Goldstein cylinder forms, the Colebrook, Haaland and Swamee-Jain friction factors, the Lyon, Seban-Shimazaki and Skupinski liquid-metal forms, the VDI and Shah mean entry forms, the two Shah-London rectangular duct forms and the rectangular hydraulic diameter. The Python package now has 50 functions.

- Rust: straight, annular and pin fin efficiencies with adiabatic and convective tips, corrected fin length, and overall surface efficiency.

- Rust: with the feature `simd` on ARM64, `richardson_number_batch` uses NEON lanes. Each result has the bits of the scalar function.

## 0.1.1 (2026-12-08)

- Rust: install `ricemath-ht-conv` 0.1.1 from crates.io.
- JavaScript and TypeScript: the package `@ricemath/ht-conv` 0.1.1 is on npm (2026-12-11). It wraps the 31 functions of the library in a WebAssembly module. Each result has the same bits as the Rust build.
- Also in this repository, with no package registry: the C library (static and shared library, a C header, every function in `f64` and `f32`), the Perl module, the MATLAB and Octave functions, the Excel functions and the Go package. Build these packages from a checkout; see their language pages for the steps. The pages for each language show how.
- Python: the package `pyrmathhtconv` is in this repository. Install it with `pip install pyrmathhtconv` when it is on PyPI. It uses the C library through `ctypes` and needs no other package.

## 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-ht-conv`. It gives 31 functions for the Nusselt number (and related numbers) in these groups:

- Forced convection in a smooth circular tube, turbulent flow: `dittus_boelter_nusselt`,
  `gnielinski_nusselt`, `petukhov_friction_factor`, `sieder_tate_turbulent_nusselt`,
  `colburn_nusselt`, `petukhov_nusselt`.
- Forced convection in a circular tube, laminar flow with a thermal entry length: `hausen_nusselt`,
  `sieder_tate_laminar_nusselt`.
- Forced convection over a flat plate: `flat_plate_laminar_local_nusselt`,
  `flat_plate_laminar_average_nusselt`, `flat_plate_turbulent_local_nusselt`,
  `flat_plate_mixed_average_nusselt`, `churchill_ozoe_flat_plate_local_nusselt`.
- Forced convection over a cylinder and a sphere: `churchill_bernstein_cylinder_nusselt`,
  `zukauskas_cylinder_nusselt`, `whitaker_sphere_nusselt`.
- Forced convection over a tube bank: `zukauskas_tube_bank_nusselt`, `zukauskas_row_correction`,
  `tube_bank_max_velocity_ratio`.
- Natural convection on plates, cylinders and spheres: `churchill_chu_vertical_plate_nusselt`,
  `churchill_chu_vertical_plate_laminar_nusselt`, `churchill_chu_horizontal_cylinder_nusselt`,
  `churchill_sphere_natural_nusselt`.
- Natural convection on a horizontal plate: `horizontal_plate_upper_hot_nusselt`,
  `horizontal_plate_lower_hot_nusselt`.
- Natural convection in enclosures: `hollands_horizontal_enclosure_nusselt`,
  `globe_dropkin_horizontal_enclosure_nusselt`, `catton_vertical_enclosure_nusselt`,
  `macgregor_emery_vertical_enclosure_nusselt`.
- Natural convection between concentric cylinders and spheres:
  `concentric_cylinders_conductivity_ratio`, `concentric_spheres_conductivity_ratio`.

Shared features:

- Every function works with `f32` and `f64`. The crate needs no allocation and can run without the standard library.
- Each function gives an `Estimate` (the value and the name of the first input outside the validity range) or an `Error`.
- The enums `HeatFlow` and `TubeLayout` select the heat direction and the tube layout.
- Results are the same bits on every platform.
