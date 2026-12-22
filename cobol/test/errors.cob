      *> Input that the C library rejects gives a status; the process does not stop.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ERRORS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY HTCONV.
       01  BAD-RE          COMP-2 VALUE -1.0.
       01  GOOD-RE         COMP-2 VALUE 10000.0.
       01  GOOD-PR         COMP-2 VALUE 0.7.
       01  BAD-RE-F32      COMP-1 VALUE -1.0.
       01  GOOD-RE-F32     COMP-1 VALUE 10000.0.
       01  GOOD-PR-F32     COMP-1 VALUE 0.7.
       01  FLOW            BINARY-LONG VALUE 0.
       01  NULL-PTR        USAGE POINTER VALUE NULL.
       01  TEXT-PTR        USAGE POINTER.
       01  WS-STATUS       BINARY-LONG.
       01  WS-KIND         BINARY-LONG.
       01  WS-CODE         BINARY-LONG.
       01  WS-FAILS        BINARY-LONG VALUE 0.
       01  WS-LEN          BINARY-LONG.
       LINKAGE SECTION.
       01  C-TEXT          PIC X(64).
       PROCEDURE DIVISION.
       MAIN.
      *> A negative Reynolds number: status INVALID-INPUT and the field name "re".
           CALL "rm_htconv_dittus_boelter_nusselt"
               USING BY VALUE BAD-RE BY VALUE GOOD-PR BY VALUE FLOW
               BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
               RETURNING WS-STATUS
           IF FUNCTION MOD(WS-STATUS, 256) NOT = HTCONV-INVALID-INPUT
               OR DET-CODE NOT = 257
               OR DET-FIELD(1:2) NOT = "re" OR DET-FIELD(3:1) NOT = X"00"
               OR DET-REASON(1:1) = X"00"
               DISPLAY "FAIL f64 invalid input " WS-STATUS
               ADD 1 TO WS-FAILS
           END-IF
      *> The same in single precision.
           INITIALIZE HTCONV-ERROR-DETAIL
           CALL "rm_htconv_dittus_boelter_nusselt_f32"
               USING BY VALUE BAD-RE-F32 BY VALUE GOOD-PR-F32 BY VALUE FLOW
               BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
               RETURNING WS-STATUS
           IF FUNCTION MOD(WS-STATUS, 256) NOT = HTCONV-INVALID-INPUT
               DISPLAY "FAIL f32 invalid input " WS-STATUS
               ADD 1 TO WS-FAILS
           END-IF
      *> A null pointer for the result: status NULL-POINTER.
           CALL "rm_htconv_dittus_boelter_nusselt"
               USING BY VALUE GOOD-RE BY VALUE GOOD-PR BY VALUE FLOW
               BY VALUE NULL-PTR BY REFERENCE HTCONV-ERROR-DETAIL
               RETURNING WS-STATUS
           IF FUNCTION MOD(WS-STATUS, 256) NOT = HTCONV-NULL-POINTER
               DISPLAY "FAIL null pointer " WS-STATUS
               ADD 1 TO WS-FAILS
           END-IF
      *> A good call after the errors still works.
           CALL "rm_htconv_dittus_boelter_nusselt"
               USING BY VALUE GOOD-RE BY VALUE GOOD-PR BY VALUE FLOW
               BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
               RETURNING WS-STATUS
           IF WS-STATUS NOT = HTCONV-OK OR EST-VALUE <= 0
               DISPLAY "FAIL good call " WS-STATUS
               ADD 1 TO WS-FAILS
           END-IF
      *> The status helpers.
           CALL "rm_htconv_error_kind" USING BY VALUE HTCONV-INVALID-INPUT
               RETURNING WS-KIND
           IF WS-KIND NOT = HTCONV-INVALID-INPUT
               DISPLAY "FAIL error kind " WS-KIND
               ADD 1 TO WS-FAILS
           END-IF
           MOVE HTCONV-NO-VALUE TO WS-CODE
           CALL "rm_htconv_error_kind_name" USING BY VALUE WS-CODE
               RETURNING TEXT-PTR
           IF TEXT-PTR = NULL
               DISPLAY "FAIL error kind name"
               ADD 1 TO WS-FAILS
           ELSE
               SET ADDRESS OF C-TEXT TO TEXT-PTR
               MOVE 0 TO WS-LEN
               INSPECT C-TEXT TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL X"00"
               IF WS-LEN = 0
                   DISPLAY "FAIL error kind name is empty"
                   ADD 1 TO WS-FAILS
               ELSE
                   DISPLAY "kind name of NO-VALUE: " C-TEXT(1:WS-LEN)
               END-IF
           END-IF
           CALL "rm_htconv_version" RETURNING TEXT-PTR
           IF TEXT-PTR = NULL
               DISPLAY "FAIL version"
               ADD 1 TO WS-FAILS
           ELSE
               SET ADDRESS OF C-TEXT TO TEXT-PTR
               MOVE 0 TO WS-LEN
               INSPECT C-TEXT TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL X"00"
               DISPLAY "version: " C-TEXT(1:WS-LEN)
           END-IF
           IF WS-FAILS = 0
               DISPLAY "ERRORS OK"
               MOVE 0 TO RETURN-CODE
           ELSE
               DISPLAY "ERRORS FAILED: " WS-FAILS
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
