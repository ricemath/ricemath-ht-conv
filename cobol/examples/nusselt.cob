      *> Example: the Nusselt number of turbulent pipe flow (Dittus-Boelter), then a bad input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NUSSELT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY HTCONV.
       01  RE              COMP-2 VALUE 50000.0.
       01  PR              COMP-2 VALUE 7.0.
       01  BAD-RE          COMP-2 VALUE -5.0.
       01  FLOW            BINARY-LONG VALUE 0.
       01  WS-STATUS       BINARY-LONG.
       01  SHOWN           PIC -(7)9.9(4).
       01  WS-LEN          BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
           CALL "rm_htconv_dittus_boelter_nusselt"
               USING BY VALUE RE BY VALUE PR BY VALUE FLOW
               BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
               RETURNING WS-STATUS
           IF WS-STATUS = HTCONV-OK
               MOVE EST-VALUE TO SHOWN
               DISPLAY "Nusselt number: " SHOWN
               DISPLAY "Outside the validity range: " EST-OUT-OF-RANGE
           ELSE
               DISPLAY "Error, status " WS-STATUS
           END-IF
           INITIALIZE HTCONV-ERROR-DETAIL
           CALL "rm_htconv_dittus_boelter_nusselt"
               USING BY VALUE BAD-RE BY VALUE PR BY VALUE FLOW
               BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
               RETURNING WS-STATUS
           IF WS-STATUS NOT = HTCONV-OK
               MOVE 0 TO WS-LEN
               INSPECT DET-FIELD TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL X"00"
               DISPLAY "Error, status " WS-STATUS ", input " DET-FIELD(1:WS-LEN)
           END-IF
           STOP RUN.
