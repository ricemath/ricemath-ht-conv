# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64 with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Profile: release, default `std` feature, `simd` enabled, default target CPU.

Run from the repository root:

```sh
nice -n 10 cargo test --offline --locked --release -j 2 --features simd --bench batch -- --nocapture --test-threads=1
```

The program uses the Cargo test harness. It needs no new dependency.
The command prints the table rows and checks the document format.
Use `rustc --version` to record the compiler for a new run.

Each value is the median of five samples of at least 10 ms.
The unit is nanoseconds per element. A lower value is better.
Each sample repeats a call over the whole input slice.
The scalar loop calls the scalar function for each element.
Batch scalar forces the scalar kernel. Batch selected restores processor detection.
The Kernel column names the arithmetic path of the selected batch function.
Only Richardson uses AVX2 or NEON. The other two functions keep scalar kernels.
On a processor without a supported kernel, all three columns use scalar arithmetic.
These results measure AVX2. NEON was not measured.

The program allocates and fills the buffers before timing.
It warms each path once. It uses `black_box` on the slices and output.
The inputs repeat 37 first-argument values from 10000 in steps of 1000.
The second argument repeats 19 values from 0.7 in steps of 0.1.
The Petukhov friction factor is 0.018. All inputs are valid.
Checks and range flags are part of the measured calls.
After each path, the program checks result bits, errors, and range flags against the scalar loop.
These inputs are benchmark data. They are not reference fixtures.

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

The gain is smaller than expected and is not consistent.
For 1000 Richardson elements, the selected batch is faster than the scalar batch.
For 64 and 100000 Richardson elements, it is slower in this run.
The scalar paths also show large timing changes between samples and runs.
Treat these measurements as a noisy snapshot. They do not show a reliable speed gain.
Repeat the command with your inputs and processor before you choose a path for speed.
The feature keeps the same result bits regardless of timing.
