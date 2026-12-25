# Methods: estimate

Each section says what the function in `src/estimate.rs` calculates, with the symbols and units, the steps that the code does, the valid range, the errors, and where the method comes from. The result type of every function. A value outside the range gives a result with a range flag, not an error. A section that names a gap is stated also in `docs/bibliography/functions.toml` and `docs/missing-citations.txt`.

## estimate

`Estimate<T>` holds the value of a correlation and its validity flag `out_of_range`: `None` when every input is inside the range, else the name of the first input outside it (in the order of the arguments, then the derived groups such as `pe` or `gz`). `in_range` is `out_of_range.is_none()`. `checked` gives `Ok(value)` when the flag is `None`, else `Err(OutOfRange { name })`. The value is finite and greater than 0 (fin area helpers also allow 0); a function that cannot give such a value returns `NoValue`. Every function computes the value also outside its range; the caller decides. No equation, no source: this is the definition.
