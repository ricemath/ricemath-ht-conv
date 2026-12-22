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
           05 arg-d comp-2 occurs 3.
       01 f32-arg comp-1 occurs 3.
       01 ws-status binary-long.
       01 ws-pass binary-long.
       01 ws-precision binary-long.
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
               perform call-fin
               if ws-status not = 0 or ws-value not = 1
                   display "documented output differs: " ws-name
                   stop run returning 1
               end-if
               move "straight_fin_efficiency_convective_tip" to ws-name
               move 0 to arg-d(1)
               move 0 to arg-d(2)
               perform call-fin
               if ws-status not = 0 or ws-value not = 1
                   display "documented output differs: " ws-name
                   stop run returning 1
               end-if
               move "pin_fin_efficiency_adiabatic_tip" to ws-name
               move 0 to arg-d(1)
               perform call-fin
               if ws-status not = 0 or ws-value not = 1
                   display "documented output differs: " ws-name
                   stop run returning 1
               end-if
               move "pin_fin_efficiency_convective_tip" to ws-name
               move 0 to arg-d(1)
               move 0 to arg-d(2)
               perform call-fin
               if ws-status not = 0 or ws-value not = 1
                   display "documented output differs: " ws-name
                   stop run returning 1
               end-if
               move "corrected_fin_length" to ws-name
               move 1 to arg-d(1)
               move 1 to arg-d(2)
               perform call-fin
               if ws-status not = 0 or ws-value not = 2
                   display "documented output differs: " ws-name
                   stop run returning 1
               end-if
               move "overall_surface_efficiency" to ws-name
               move 0.5 to arg-d(1)
               move 1 to arg-d(2)
               move 2 to arg-d(3)
               perform call-fin
               if ws-status not = 0 or ws-value not = 0.75
                   display "documented output differs: " ws-name
                   stop run returning 1
               end-if
               move "annular_fin_efficiency_adiabatic_tip" to ws-name
               move 1 to arg-d(1)
               move 1 to arg-d(2)
               perform call-fin
               if ws-status not = 0 or ws-value not = 1
                   display "documented output differs: " ws-name
                   stop run returning 1
               end-if
               move "annular_fin_efficiency_convective_tip" to ws-name
               move 1 to arg-d(1)
               move 1 to arg-d(2)
               move 1 to arg-d(3)
               perform call-fin
               if ws-status not = 0 or ws-value not = 1
                   display "documented output differs: " ws-name
                   stop run returning 1
               end-if
           end-perform.
       call-fin.
           evaluate ws-name
             when "straight_fin_efficiency_adiabatic_tip"
               if ws-precision = 2
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_straight_fin_efficiency_adiabatic_tip_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
                   move EST32-VALUE to ws-value
               else
               CALL "rm_htconv_straight_fin_efficiency_adiabatic_tip"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
                   move EST-VALUE to ws-value
               end-if
             when "straight_fin_efficiency_convective_tip"
               if ws-precision = 2
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_straight_fin_efficiency_convective_tip_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
                   move EST32-VALUE to ws-value
               else
               CALL "rm_htconv_straight_fin_efficiency_convective_tip"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
                   move EST-VALUE to ws-value
               end-if
             when "pin_fin_efficiency_adiabatic_tip"
               if ws-precision = 2
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_pin_fin_efficiency_adiabatic_tip_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
                   move EST32-VALUE to ws-value
               else
               CALL "rm_htconv_pin_fin_efficiency_adiabatic_tip"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
                   move EST-VALUE to ws-value
               end-if
             when "pin_fin_efficiency_convective_tip"
               if ws-precision = 2
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_pin_fin_efficiency_convective_tip_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
                   move EST32-VALUE to ws-value
               else
               CALL "rm_htconv_pin_fin_efficiency_convective_tip"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
                   move EST-VALUE to ws-value
               end-if
             when "corrected_fin_length"
               if ws-precision = 2
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_corrected_fin_length_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
                   move EST32-VALUE to ws-value
               else
               CALL "rm_htconv_corrected_fin_length"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
                   move EST-VALUE to ws-value
               end-if
             when "overall_surface_efficiency"
               if ws-precision = 2
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_overall_surface_efficiency_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
                   move EST32-VALUE to ws-value
               else
               CALL "rm_htconv_overall_surface_efficiency"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
                   move EST-VALUE to ws-value
               end-if
             when "annular_fin_efficiency_adiabatic_tip"
               if ws-precision = 2
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_annular_fin_efficiency_adiabatic_tip_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
                   move EST32-VALUE to ws-value
               else
               CALL "rm_htconv_annular_fin_efficiency_adiabatic_tip"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
                   move EST-VALUE to ws-value
               end-if
             when "annular_fin_efficiency_convective_tip"
               if ws-precision = 2
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_annular_fin_efficiency_convective_tip_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
                   move EST32-VALUE to ws-value
               else
               CALL "rm_htconv_annular_fin_efficiency_convective_tip"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
                   move EST-VALUE to ws-value
               end-if
             when other
               stop run returning 1
           end-evaluate.
