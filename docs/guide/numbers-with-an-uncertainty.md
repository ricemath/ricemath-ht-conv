# Numbers with an uncertainty

Use this page when an input is a measurement and you want to know how far the result may be off. If you only need the result, skip this page: the plain calls in the other guides are enough.

## When to use it

Use an uncertain call when you can say how far each measured input may be off. Give each input as a measured number: a value and a `std_dev`. The call returns the result with its own `std_dev`.

A `std_dev` is one standard deviation. It has the unit of its input. For a temperature it is a difference, not a point on a scale. A `std_dev` of 0 means the input is exact. If all inputs are exact, the result `std_dev` is 0.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its result type and its error messages. It gives the same result bits as before. It is no slower. It takes no new argument. You install nothing more.

You can use the whole library and never read the rest of this page.

## From the plain call to the uncertain call

The change is small. Give one measured number for each input, in the order of the plain function. The value of the uncertain result has the same bits as the plain result.

Rust, plain call and uncertain call. The input `re` is 20 000 with a `std_dev` of 200. The input `pr` is exact.

The `Measured` type is shared by the ricemath libraries (it is `ricemath_core::measured::Measured`), so a measured value of one library goes into a `_u` function of another with no conversion.

```rust
use ricemath_ht_conv::Measured;
use ricemath_ht_conv::internal_classic::{colburn_nusselt, colburn_nusselt_u};
use std::io::Write;

// Plain call: numbers in, an Estimate out.
let plain = colburn_nusselt(2.0e4_f64, 0.7)?;
// Uncertain call: one measured number for each input, in the same order.
let re = Measured::new(2.0e4_f64, 200.0)?;
let uncertain = colburn_nusselt_u(re, Measured::exact(0.7))?;
writeln!(std::io::stdout(), "plain Nu = {:.4}", plain.value)?;
writeln!(std::io::stdout(), "uncertain Nu = {:.4}", uncertain.value)?;
writeln!(std::io::stdout(), "std_dev = {:.4}", uncertain.std_dev)?;
// A warning: re is 10 100, and 2 std_dev below it leaves the good range.
let low = colburn_nusselt_u(Measured::new(1.01e4_f64, 100.0)?, Measured::exact(0.7))?;
writeln!(std::io::stdout(), "{low}")?;
Ok(())
```

<!-- expected output of the Rust example -->

```text
plain Nu = 56.3531
uncertain Nu = 56.3531
std_dev = 0.4508
32.62503215482626 +/- 0.25841609627585155 (warning: near_limit: re)
```

Python and R use the same function name. The table shows both calls side by side.

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `ht.colburn_nusselt(2.0e4, 0.7)` | `ht.colburn_nusselt(re_m, 0.7)` |
| R | `colburn_nusselt(2e4, 0.7)` | `colburn_nusselt(re_m, 0.7)` |

Here `re_m` is a measured number: in Python an object with the attributes `nominal` and `std_dev`, in R an S3 object that answers `nominal()` and `std_dev()`. The [Python page](../python.md) has a complete example with its output. In Python the result of an uncertain call has `value.nominal` and `value.std_dev`.

Other languages follow the same rule:

- C#: the same name, with `Measured` values in place of plain numbers. The result has `Value`, `StdDev`, `Gradient` and `Warnings`. See the [C# page](../../csharp/README.md).
- Java, Ada and Fortran: the same name, with measured numbers in place of plain numbers.
- Go: the name ends in `U`. See the [Go page](../go.md).
- COBOL: the name ends in `_u`.
- Excel: the name ends in `_U`. See the [Excel page](../excel.md). A cell holds one number, so the cells give the value and the `std_dev` separately.
- JavaScript, Perl and MATLAB: the inputs count as independent. See the [JavaScript page](../wasm.md), the [Perl page](../perl.md) and the [MATLAB page](../matlab.md).

## How a warning looks

A warning `near_limit` means that the nominal value plus or minus 2 `std_dev` of an input leaves the good range of that input. You get the full result and a warning that names the input. It is not a failure.

- Rust: the result has a `warning` field. It prints as `near_limit: re`, as in the example above.
- Python: the call raises a `NearLimitWarning` and still returns the result.
- R: the call gives the `near_limit` warning and returns the result.
- C#: the result has `Warnings`, and `ToString()` shows them.

A nominal value outside the good range gives the same error as the plain call.

A few functions change their formula at a point. Near such a point (a corner), the result is given with the warning, and you get the larger `std_dev` of the two sides. The numbers for each function are in [the function list](../pages/functions.md#numbers-with-an-uncertainty).

## When an output is unavailable

At a jump, the value changes by a step that is larger than the `std_dev`. A `std_dev` for that output would be wrong, so the call does not give one. That output is unavailable, with a reason. The other outputs of the same call are normal.

If the function has only one output, or no output is left, the call gives an error. In Rust this is `UncertainError::Unavailable`. In Python it is `NoValueError`.

What to do: move the nominal value away from the jump, or use the plain call and add your own margin.

## Correlated inputs

By default the inputs count as independent. If two inputs depend on each other, give the correlation. In Rust the `_propagate` form of each function takes a correlation matrix. In Python, give a measured type that has a `covariance(other)` method. Two calls that use one measured input keep their correlation.

The output variance is the sum over all pairs of inputs i and j of `g[i] g[j] u[i] u[j] r[i][j]`. Here `g` is the partial derivative, `u` is the `std_dev` and `r` is the correlation matrix. With no matrix, `r` is the identity.

## The method is first order

The result `std_dev` follows from the slope of the function at the nominal point. It is exact for a straight line and good when each `std_dev` is small against the range over which the slope changes. For a large `std_dev` on a strongly curved function, check the result with a few plain calls at the ends of the range.

A bad `std_dev` (negative, infinite or not a number) gives an error that names `std_dev`.
