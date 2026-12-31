# Language coverage

Each language folder of this library has the same functions as the C header. When a language
cannot have a function, the table below gives the technical reason. A function that is not
written yet is not in this table. It is in `tools/language_gaps.txt`, and that list only becomes
shorter. The check `tools/check_language_functions.py` runs in the gate.

| language | function | reason |
| --- | --- | --- |
| wasm | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| wasm | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| python | `*_i64` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
| python | `*_ratio` | This binding accepts floating-point inputs; the C integer and ratio forms require its own number-forms task. |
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
