# pyrmathhtconv

Convective heat-transfer correlations (31 Nusselt-number functions, f64 and f32) for Python.
The wheel holds the C library of the Rust crate
[ricemath-ht-conv](https://github.com/ricemath/ricemath-ht-conv-rust) and calls it with ctypes.
It has no runtime dependency.

```sh
pip install pyrmathhtconv
```

```python
import pyrmathhtconv as ht

print(ht.gnielinski_nusselt(1.0e4, 0.7, 0.0309).value)
```

Licence: MIT OR Apache-2.0. Documentation:
[docs/python.md](https://github.com/ricemath/ricemath-ht-conv-rust/blob/main/docs/python.md).
