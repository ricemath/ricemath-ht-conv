      *> Example: the same Nusselt number with and without an uncertainty, and note access.
      *> The plain call is unchanged. The -U paragraph adds a std_dev, a gradient and a note.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY HTCONV.
       COPY "HTCONV-U.cpy".
       01  SHOWN           PIC -(7)9.9(4).
       01  WS-LEN          BINARY-LONG.
       01  WS-NOTE-KIND    BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN.
      *> A well inside the limits: no note.
           MOVE 50000.0 TO U-VALUE(1)
           MOVE 7.0 TO U-VALUE(2)
           MOVE 500.0 TO U-STD-DEV(1)
           MOVE 0.07 TO U-STD-DEV(2)
           MOVE 0 TO U-FIXED
           MOVE 0 TO U-USE-CORR
           PERFORM DITTUS-BOELTER-NUSSELT-U
           PERFORM SHOW-RESULT
      *> Correlated inputs: the full correlation-weighted sum.
           MOVE 1 TO U-USE-CORR
           MOVE 1.0 TO U-CORR(1)
           MOVE 0.5 TO U-CORR(2)
           MOVE 0.5 TO U-CORR(3)
           MOVE 1.0 TO U-CORR(4)
           PERFORM DITTUS-BOELTER-NUSSELT-U
           PERFORM SHOW-RESULT
      *> Two standard deviations reach below the lower limit of re: near_limit, still a result.
           MOVE 0 TO U-USE-CORR
           MOVE 10500.0 TO U-VALUE(1)
           MOVE 7.0 TO U-VALUE(2)
           MOVE 500.0 TO U-STD-DEV(1)
           MOVE 0.07 TO U-STD-DEV(2)
           PERFORM COLBURN-NUSSELT-U
           PERFORM SHOW-RESULT
      *> A negative std_dev is an error that names std_dev.
           MOVE -1.0 TO U-STD-DEV(1)
           INITIALIZE HTCONV-ERROR-DETAIL
           PERFORM COLBURN-NUSSELT-U
           PERFORM SHOW-RESULT
           STOP RUN.
       SHOW-RESULT.
           IF U-STATUS = HTCONV-OK
               MOVE U-OUT-VALUE TO SHOWN
               DISPLAY "value " SHOWN
               MOVE U-OUT-STD-DEV TO SHOWN
               DISPLAY "std_dev " SHOWN
               MOVE U-GRAD(1) TO SHOWN
               DISPLAY "gradient 1 " SHOWN
               DIVIDE U-OUT-NOTE BY 256 GIVING WS-LEN REMAINDER WS-NOTE-KIND
               DISPLAY "note kind " WS-NOTE-KIND " input position " WS-LEN
               IF U-OUT-NOTE NOT = 0
                   PERFORM NOTE-TEXT-U
                   MOVE 0 TO WS-LEN
                   INSPECT U-NOTE-TEXT TALLYING WS-LEN
                       FOR CHARACTERS BEFORE INITIAL X"00"
                   DISPLAY "note " U-NOTE-TEXT(1:WS-LEN)
               END-IF
           ELSE
               MOVE 0 TO WS-LEN
               INSPECT DET-FIELD TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL X"00"
               DISPLAY "error, status " U-STATUS ", input " DET-FIELD(1:WS-LEN)
           END-IF.
           COPY "htconv_u_proc.cpy".
