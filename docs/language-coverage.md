# Language coverage

Each language folder of this library has the same functions as the C header. When a language
cannot have a function, the table below gives the technical reason. The C integer and ratio
forms belong to each language's own number-forms task; the table records the current
floating-point input limitation. Other functions that are not written yet are in
`tools/language_gaps.txt`, and that list only becomes shorter. The check `tools/check_language_functions.py` runs in the gate.

| language | function | reason |
| --- | --- | --- |
<<<<<<< HEAD
| wasm | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| wasm | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
=======
| wasm | `*_i64` | A whole number is a `bigint` argument of the `Ratio` form of the same function, so the package has no separate `I64` function. |
| python | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| python | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
>>>>>>> 6179d5af40858b0f70f2ce2bb880bc446ca89b08
| go | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| go | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| ada | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| ada | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| r | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| r | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| java | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| java | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| csharp | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| csharp | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| fortran | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| fortran | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| cobol | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| cobol | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| perl | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| perl | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| matlab | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| matlab | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| excel | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| excel | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| excel-xll | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| excel-xll | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| excel | zuber_large_plate_constant | The add-in calls the wasm dispatcher, whose function table has no entry point for this zero argument scalar constant. |
