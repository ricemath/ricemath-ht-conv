# pyrmathhtconv: notes for Python users

## Number types

A real argument accepts a `float`, an `int` or another real number such as a `Fraction`.
The result value is always a Python `float`.

```python
import pyrmathhtconv as ht

assert ht.colburn_nusselt(10000, 0.7) == ht.colburn_nusselt(1.0e4, 0.7)
```

## The binary32 functions

Each function has a twin with the suffix `_f32`, for example `colburn_nusselt_f32`.
The twin rounds the inputs to binary32 and calculates in binary32.
It returns the exact binary32 result as a Python `float`.

## One value in each call

A function does not accept a list, a tuple, an array or a `memoryview` as a number.
Use a loop or a comprehension for many values.

```python
import pyrmathhtconv as ht

values = [ht.colburn_nusselt(re, 0.7).value for re in (1.0e4, 2.0e4)]
```

## Wrong argument types

A wrong type for a number or an enum raises `ctypes.ArgumentError`.
This class is not a subclass of `TypeError`.
A missing argument raises `TypeError`.
A `rows` value that is not an `int` also raises `TypeError`.

```python
import ctypes

import pyrmathhtconv as ht

try:
    ht.colburn_nusselt("10000", 0.7)
except ctypes.ArgumentError as error:
    print(error)
```

## NaN and infinity

A NaN or infinite input is not valid.
For example, such a value of `re` raises `InvalidInputError`.

```python
import math

import pyrmathhtconv as ht

for bad in (math.nan, math.inf):
    try:
        ht.colburn_nusselt(bad, 0.7)
    except ht.InvalidInputError as error:
        print(error.name, error.reason)
```

## Validity ranges

An input outside the validity range does not raise an exception.
The result has a value, and `out_of_range` names the first group that is out of range.

```python
import pyrmathhtconv as ht

assert ht.colburn_nusselt(1.0e3, 0.7).out_of_range == "re"
```

## The result object

Each function returns an `Estimate`, which is a frozen dataclass.
It has the fields `value` and `out_of_range`.
It is not a tuple, so you cannot unpack it.

## Exceptions and status codes

| Python exception | Also a subclass of | Rust error | C status kind |
| --- | --- | --- | --- |
| `InvalidInputError` | `ValueError` | `Error::InvalidInput` | 1 |
| `NoValueError` | `ArithmeticError` | `Error::NoValue` | 2 |
| `OutOfRangeError` | `ArithmeticError` | `Error::OutOfRange` | 3 |

Each of these classes is a subclass of `HtconvError`.
An exception has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
For a known argument position, `status` is `kind + 256 * (position + 1)`.

## Keyword arguments and defaults

You can give each argument by position or by name.
No argument has a default value.

```python
import pyrmathhtconv as ht

assert ht.colburn_nusselt(pr=0.7, re=1.0e4) == ht.colburn_nusselt(1.0e4, 0.7)
```

## Enum arguments

`HeatFlow` and `TubeLayout` are integer enums.
An enum argument accepts the member or its integer code.

```python
import pyrmathhtconv as ht

member = ht.dittus_boelter_nusselt(1.0e4, 0.7, ht.HeatFlow.TO_FLUID)
assert member == ht.dittus_boelter_nusselt(1.0e4, 0.7, 0)
```

## Threads and the GIL

The compiled module releases the GIL while the Rust core calculates.
The ctypes layer also releases the GIL during the C call.
The library keeps no state between calls, so threads can call the functions at the same time.

## Compiled module or ctypes layer

The package uses the compiled pyo3 module when it imports.
Otherwise, it uses the ctypes layer over the C library.
Both give the same bits and the same exception class names.
This code shows the layer in use:

```python
import pyrmathhtconv as ht

print(ht.colburn_nusselt.__module__)
```

The name `pyrmathhtconv._native_pyo3` shows the compiled module.
The name `pyrmathhtconv._functions` shows the ctypes layer.

## Differences from the Rust API

- Python has all functions in one namespace. Rust has them in modules such as `internal_classic`.
- Rust functions are generic over the float type. Python uses the `_f32` suffix for binary32.
- Rust returns a `Result`. Python returns an `Estimate` or raises an exception.
- In Python, `out_of_range` is a string or `None`.
- Python writes `HeatFlow.TO_FLUID`. Rust writes `HeatFlow::ToFluid`.

## Units

All inputs and outputs are dimensionless.

## Version

`pyrmathhtconv.__version__` is the version of the library that the package uses.

## Source package and free-threaded Python

The source package holds the Rust sources of the library, `capi/` and `python/pyo3/`; it holds no built C library. The pyo3 module keeps every exported C function (the list `python/pyo3/src/keep.rs` comes from `tools/gen_keep.py`), and the ctypes layer loads the C functions from the module file when it finds no other library. The wheels workflow builds the free-threaded wheels for Python 3.14t with `--no-default-features --features free-threaded`; they declare that they do not need the GIL, and their artifacts, like the source package, have names that start with `extra-`.
