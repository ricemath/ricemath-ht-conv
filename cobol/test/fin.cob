       identification division.
       program-id. fin.
       environment division.
       input-output section.
       file-control.
           select refs assign to ws-path organization line sequential
               file status ws-fs.
       data division.
       file section.
       fd refs.
       01 ref-line pic x(1024).
       working-storage section.
       copy HTCONV.
       01 ws-path pic x(128).
       01 ws-fs pic xx.
       01 ws-name pic x(64).
       01 fields.
           05 raw-field pic x(128) occurs 5.
       01 args.
           05 arg-d comp-2 occurs 12.
       01 f32-arg comp-1 occurs 12.
       01 i32-arg binary-long occurs 12.
       01 u32-arg binary-long unsigned occurs 12.
       01 ws-status binary-long.
       01 ws-pass binary-long.
       01 ws-precision binary-long.
       01 ws-prec pic xxx.
       01 ws-i binary-long.
       01 ws-count binary-long value 0.
       01 ws-oracle comp-2.
       01 ws-k comp-2.
       01 ws-tol comp-2.
       01 ws-value comp-2.
       01 WS-WIDE comp-2.
       01 WS-RANGE binary-long.
       procedure division.
       main.
           perform varying ws-pass from 1 by 1 until ws-pass > 2
               if ws-pass = 1
                   move "tests/data/fin/fin.tsv" to ws-path
               else
                   move "tests/data/fin/annular_fin.tsv" to ws-path
               end-if
               open input refs
               if ws-fs not = "00" stop run returning 1 end-if
               perform until ws-fs not = "00"
                   read refs
                   if ws-fs = "00" and ref-line(1:1) not = "#"
                       and ref-line(1:8) not = "function"
                       and ref-line(1:8) not = "inner_mr"
                       perform check-row
                   end-if
               end-perform
               close refs
           end-perform
           if ws-count < 480 stop run returning 1 end-if
           perform check-examples
           display "COBOL fin references and errors: " ws-count
           stop run.
       check-row.
           if ws-pass = 1
               unstring ref-line delimited by x"09" into ws-name
                   raw-field(1) raw-field(2) raw-field(3)
                   raw-field(4) raw-field(5)
               end-unstring
           else
               move "annular_fin_efficiency_convective_tip" to ws-name
               unstring ref-line delimited by x"09" into
                   raw-field(1) raw-field(2) raw-field(3) raw-field(4)
               end-unstring
           end-if
           perform varying ws-i from 1 by 1 until ws-i > 3
               compute arg-d(ws-i) = function numval-f(raw-field(ws-i))
           end-perform
           compute ws-oracle = function numval-f(raw-field(4))
           compute ws-k = function numval-f(raw-field(5))
           perform varying ws-precision from 1 by 1 until ws-precision > 2
               if ws-precision = 1
                   compute ws-tol = ws-k / 4503599627370496
               else
                   compute ws-tol = ws-k / 8388608
               end-if
               if ws-pass = 2
                   move 2.0e-11 to ws-tol
                   if ws-precision = 2 move 4.0e-6 to ws-tol end-if
               end-if
               perform call-fin
               if ws-status not = 0
                   display "fin status " ws-name " " ws-status
                   stop run returning 1
               end-if
               if function abs(ws-value - ws-oracle) >
                   ws-tol * function abs(ws-oracle)
                   display "fin value " ws-name " " ws-value
                   stop run returning 1
               end-if
               add 1 to ws-count
           end-perform
           move -1 to arg-d(1)
           perform varying ws-precision from 1 by 1 until ws-precision > 2
               perform call-fin
               if ws-status not = 257 stop run returning 1 end-if
           end-perform.
       check-examples.
           perform varying ws-precision from 1 by 1 until ws-precision > 2
               move "straight_fin_efficiency_adiabatic_tip" to ws-name
               move 0 to arg-d(1)
               move 1 to ws-oracle
               perform check-example
               move "straight_fin_efficiency_convective_tip" to ws-name
               move 0 to arg-d(1)
               move 0 to arg-d(2)
               move 1 to ws-oracle
               perform check-example
               move "pin_fin_efficiency_adiabatic_tip" to ws-name
               move 0 to arg-d(1)
               move 1 to ws-oracle
               perform check-example
               move "pin_fin_efficiency_convective_tip" to ws-name
               move 0 to arg-d(1)
               move 0 to arg-d(2)
               move 1 to ws-oracle
               perform check-example
               move "corrected_fin_length" to ws-name
               move 1 to arg-d(1)
               move 1 to arg-d(2)
               move 2 to ws-oracle
               perform check-example
               move "overall_surface_efficiency" to ws-name
               move 0.5 to arg-d(1)
               move 1 to arg-d(2)
               move 2 to arg-d(3)
               move 0.75 to ws-oracle
               perform check-example
               move "annular_fin_efficiency_adiabatic_tip" to ws-name
               move 1 to arg-d(1)
               move 1 to arg-d(2)
               move 1 to ws-oracle
               perform check-example
               move "annular_fin_efficiency_convective_tip" to ws-name
               move 1 to arg-d(1)
               move 1 to arg-d(2)
               move 1 to arg-d(3)
               move 1 to ws-oracle
               perform check-example
           end-perform.
       call-fin.
           move "f64" to ws-prec
           if ws-precision = 2 move "f32" to ws-prec end-if
           COPY "dispatch.cpy".
           move ws-wide to ws-value.
       check-example.
           perform call-fin
           if ws-status not = 0 or ws-value not = ws-oracle
               display "documented output differs: " ws-name
               stop run returning 1
           end-if.
