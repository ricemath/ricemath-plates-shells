      * Replay of the reference file tests/data/circular_offcentre.tsv
      * through the C library, called with CALL from COBOL, then one
      * invalid input (terms 0).
      * Usage: replay_offcentre <circular_offcentre.tsv>
      * Exit code 0 when every row agrees and the invalid input fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAYOFFCENTRE.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO DYNAMIC FNAME
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  CASES.
       01  CASE-LINE            PIC X(1500).
       WORKING-STORAGE SECTION.
       COPY RMPSCODE.
       COPY RMPSDET.
       COPY RMPSPLAT.
       COPY RMPSRES.
       01  FNAME                PIC X(256).
       01  EOF-FLAG             PIC X VALUE "N".
       01  F-FUNC               PIC X(32).
       01  F-EDGE               PIC X(16).
       01  F-CASE               PIC X(16).
       01  F-ARGS               PIC X(600).
       01  F-INDEX              PIC X(8).
       01  F-ERROR              PIC X(64).
       01  F-O                  PIC X(40).
       01  F-SCALE              PIC X(40).
       01  F-K                  PIC X(40).
       01  TOK                  PIC X(40) OCCURS 9.
       01  TMP                  PIC X(64).
       01  I                    PIC 9(4) COMP-5.
       01  A                    COMP-2 OCCURS 9.
       01  Y                    COMP-2 OCCURS 4.
       01  O-VAL                COMP-2.
       01  SCALE-VAL            COMP-2.
       01  K-VAL                COMP-2.
       01  EPS                  COMP-2.
       01  IDX                  PIC 9(4) COMP-5.
       01  TERMS                PIC 9(9) COMP-5.
       01  STATUS-CODE          PIC S9(9) COMP-5.
       01  KIND                 PIC S9(9) COMP-5.
       01  WITHIN               PIC S9(9) COMP-5.
       01  EDGE-CODE            PIC S9(9) COMP-5.
       01  ROWS-CHECKED         PIC 9(9) VALUE 0.
       01  ROWS-FAILED          PIC 9(9) VALUE 0.
       01  INVALID-FAILED       PIC 9(9) VALUE 0.
       01  AT-ARR.
           05  AT-V             COMP-2 OCCURS 2.
       01  ZERO-TERMS           PIC 9(9) COMP-5 VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT FNAME FROM COMMAND-LINE
           MOVE SPACES TO TMP
           STRING "2.220446049250313e-16" X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP EPS
           PERFORM REPLAY-FILE
           PERFORM INVALID-INPUT
           DISPLAY "offcentre replay rows checked " ROWS-CHECKED
                   " failed " ROWS-FAILED
                   " invalid-input failures " INVALID-FAILED
           MOVE 0 TO RETURN-CODE
           IF ROWS-CHECKED NOT = 432 OR ROWS-FAILED > 0
               OR INVALID-FAILED > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       REPLAY-FILE.
           MOVE "N" TO EOF-FLAG
           OPEN INPUT CASES
           PERFORM UNTIL EOF-FLAG = "Y"
               READ CASES
                   AT END MOVE "Y" TO EOF-FLAG
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE CASES.

       ONE-ROW.
           IF CASE-LINE(1:1) = "#" OR CASE-LINE(1:8) = "function"
               EXIT PARAGRAPH
           END-IF
           UNSTRING CASE-LINE DELIMITED BY X"09" INTO F-FUNC
               F-EDGE F-CASE F-ARGS F-INDEX F-ERROR F-O F-SCALE F-K
           MOVE SPACES TO TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6)
               TOK(7) TOK(8) TOK(9)
           UNSTRING F-ARGS DELIMITED BY "," OR SPACE INTO
               TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6) TOK(7) TOK(8)
               TOK(9)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 9
               MOVE 0 TO A(I)
               IF TOK(I) NOT = SPACES
                   MOVE SPACES TO TMP
                   STRING TOK(I) DELIMITED BY SPACE X"00" INTO TMP
                   CALL "rm_cobol_strtod" USING TMP A(I)
               END-IF
           END-PERFORM
           COMPUTE IDX = FUNCTION NUMVAL(F-INDEX) + 1
           IF F-EDGE = "clamped"
               MOVE 1 TO EDGE-CODE
           ELSE
               MOVE 0 TO EDGE-CODE
           END-IF
           MOVE A(1) TO RM-PLATE-E
           MOVE A(2) TO RM-PLATE-H
           MOVE A(3) TO RM-PLATE-NU
           MOVE A(7) TO AT-V(1)
           MOVE A(8) TO AT-V(2)
           MOVE A(9) TO TERMS
           CALL "rm_platesshells_circular_offcentre" USING
               BY REFERENCE RM-PLATE
               BY VALUE EDGE-CODE
               BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
               BY REFERENCE AT-ARR
               BY VALUE TERMS
               BY REFERENCE RM-OFFCENTRE RM-DETAIL
               RETURNING STATUS-CODE
           MOVE RM-OC-W TO Y(1)
           MOVE RM-OC-MR TO Y(2)
           MOVE RM-OC-MT TO Y(3)
           MOVE RM-OC-MRT TO Y(4)
           ADD 1 TO ROWS-CHECKED
           PERFORM CHECK-VALUE.

       CHECK-VALUE.
           MOVE SPACES TO TMP
           STRING F-O DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP O-VAL
           MOVE SPACES TO TMP
           STRING F-SCALE DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP SCALE-VAL
           MOVE SPACES TO TMP
           STRING F-K DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP K-VAL
           MOVE 0 TO WITHIN
           IF STATUS-CODE = 0
               CALL "rm_cobol_within" USING Y(IDX) O-VAL SCALE-VAL
                   K-VAL EPS WITHIN
           END-IF
           IF WITHIN NOT = 1
               ADD 1 TO ROWS-FAILED
               IF ROWS-FAILED < 20
                   DISPLAY "FAIL " F-FUNC " " F-EDGE
                           " index " F-INDEX " status " STATUS-CODE
               END-IF
           END-IF.

      * Terms 0: status must be not 0 and the kind must be invalid input.
       INVALID-INPUT.
           MOVE 12 TO RM-PLATE-E
           MOVE 1 TO RM-PLATE-H
           MOVE 0.3 TO RM-PLATE-NU
           MOVE 0.5 TO AT-V(1)
           MOVE 1 TO AT-V(2)
           MOVE 1 TO EDGE-CODE
           MOVE 1 TO A(4)
           MOVE 1 TO A(5)
           MOVE 0.5 TO A(6)
           CALL "rm_platesshells_circular_offcentre" USING
               BY REFERENCE RM-PLATE
               BY VALUE EDGE-CODE
               BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
               BY REFERENCE AT-ARR
               BY VALUE ZERO-TERMS
               BY REFERENCE RM-OFFCENTRE RM-DETAIL
               RETURNING STATUS-CODE
           CALL "rm_platesshells_error_kind" USING
               BY VALUE STATUS-CODE RETURNING KIND
           IF STATUS-CODE = 0 OR KIND NOT = RM-INVALID-INPUT
               ADD 1 TO INVALID-FAILED
               DISPLAY "INVALID-INPUT NOT REJECTED status "
                       STATUS-CODE
           END-IF.
