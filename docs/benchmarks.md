# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64 with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Profile: release, default `std` feature, `simd` enabled, default target CPU.

```sh
nice -n 10 cargo test --offline --locked --release -j 2 --features simd --bench batch -- --nocapture --test-threads=1
```

Values are median ns/element from five samples of at least 10 ms. Lower is better.
Batch scalar forces scalar. Batch selected uses CPU detection. Only Richardson uses SIMD (AVX2 here).
Setup and warmup are not timed. Each path checks bits, errors, and flags against the scalar loop.

| Function | Type | Elements | Scalar loop ns/element | Batch scalar ns/element | Batch selected ns/element | Kernel |
|---|---|---|---|---|---|---|
| `flat_plate_laminar_local_nusselt_batch` | f32 | 64 | 33.800 | 29.027 | 41.949 | scalar |
| `flat_plate_laminar_local_nusselt_batch` | f32 | 1000 | 22.827 | 23.735 | 24.134 | scalar |
| `flat_plate_laminar_local_nusselt_batch` | f32 | 100000 | 41.184 | 43.700 | 23.674 | scalar |
| `petukhov_nusselt_batch` | f32 | 64 | 51.023 | 52.004 | 52.082 | scalar |
| `petukhov_nusselt_batch` | f32 | 1000 | 50.210 | 51.288 | 51.307 | scalar |
| `petukhov_nusselt_batch` | f32 | 100000 | 46.980 | 46.557 | 78.343 | scalar |
| `richardson_number_batch` | f32 | 64 | 16.584 | 17.578 | 18.001 | avx2 |
| `richardson_number_batch` | f32 | 1000 | 20.941 | 22.496 | 15.394 | avx2 |
| `richardson_number_batch` | f32 | 100000 | 17.689 | 15.740 | 18.235 | avx2 |
| `flat_plate_laminar_local_nusselt_batch` | f64 | 64 | 61.669 | 44.504 | 44.582 | scalar |
| `flat_plate_laminar_local_nusselt_batch` | f64 | 1000 | 41.049 | 43.852 | 43.782 | scalar |
| `flat_plate_laminar_local_nusselt_batch` | f64 | 100000 | 41.137 | 43.673 | 43.608 | scalar |
| `petukhov_nusselt_batch` | f64 | 64 | 57.655 | 58.360 | 80.863 | scalar |
| `petukhov_nusselt_batch` | f64 | 1000 | 71.257 | 65.234 | 84.325 | scalar |
| `petukhov_nusselt_batch` | f64 | 100000 | 60.239 | 58.620 | 64.657 | scalar |
| `richardson_number_batch` | f64 | 64 | 12.449 | 16.154 | 20.787 | avx2 |
| `richardson_number_batch` | f64 | 1000 | 16.879 | 11.357 | 10.550 | avx2 |
| `richardson_number_batch` | f64 | 100000 | 10.565 | 11.439 | 18.725 | avx2 |

The gain is smaller than expected and varies with size. This noisy run shows no reliable speed gain.
Repeat with your inputs and processor before you choose a path for speed. Result bits stay the same.

# Plain scalar call benchmark

Time per call of the three most used scalar functions, before any uncertainty support. It is the
reference for later changes: a caller who does not want uncertainty must see no slowdown.

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64 with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Profile: release, default `std` feature, default target CPU.

```sh
nice -n 10 cargo test --offline --locked --release -j 2 --bench plain_calls plain_call_times -- --nocapture --test-threads=1
```

Method: five samples of 200000 calls each, the median is shown. The inputs change on each call
(`re` from 10000 to 19990, `pr` from 0.7 to 5.7) and pass through `black_box`, so the call is not
removed. The loop sums the values. `dittus_boelter_nusselt` uses `HeatFlow::ToFluid`;
`gnielinski_nusselt` uses `fd` 0.02. Setup is not timed. Lower is better. Single runs vary by
several tens of percent; compare with the same method on the same processor.

| Function | Type | ns/call |
|---|---|---|
| flat_plate_laminar_local_nusselt | f64 | 60.363 |
| dittus_boelter_nusselt | f64 | 156.903 |
| gnielinski_nusselt | f64 | 67.838 |
| flat_plate_laminar_local_nusselt | f32 | 37.811 |
| dittus_boelter_nusselt | f32 | 199.536 |
| gnielinski_nusselt | f32 | 70.510 |
