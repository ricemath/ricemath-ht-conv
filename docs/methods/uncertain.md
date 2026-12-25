# Methods: uncertain

## measured

`Measured<T>` holds a value and its standard deviation, in the unit of the value. `new(value,
std_dev)` returns `UncertainError::BadStdDev` when `std_dev` is negative, infinite or NaN, and
does not check `value` (the function that receives it does). `exact(value)` sets `std_dev` to 0.
`value()` and `std_dev()` return the two fields. These are definitions and plain accessors; no
formula or outside source is used.
