Mutants not caught before this row: 5; killed by this row: 5; listed as equivalent: 0.

| Location | Mutation | Test that kills it |
| --- | --- | --- |
| capi/src/lib.rs `assisting_flag` | body replaced by `Ok(false)` or `Ok(true)` | `assisting_flag_zero_is_opposing`, `assisting_flag_one_is_assisting` |
| capi/src/lib.rs `assisting_flag` | delete match arm 0 or arm 1 | the same two tests, and `assisting_flag_rejects_other_codes` |
| capi/src/lib.rs `rm_htconv_error_kind` | return 1 | `error_kind_is_code_and_255` |

## Timeout

`copy_text`, `-=` changed to `/=` in the loop that steps back to a char boundary: the loop has no
other limit. With `/=`, `len` never changes (`len / 1`), so a text cut inside a multibyte char loops
forever. The test `copy_text_cuts_at_a_char_boundary_and_keeps_the_nul` (in `capi/src/lib.rs`) feeds
such a text, so the run with this mutant does not end and is stopped by the timeout. The real code
ends: each step lowers `len`, and `len` 0 is always a char boundary. No code change is made here.
