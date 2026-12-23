      * Replay of the reference files tests/data/annular_edges.tsv and
      * tests/data/levy_edges.tsv through the C library, called with
      * CALL from COBOL, then one invalid input for each function.
      * Usage: replay_edges <annular_edges.tsv> <levy_edges.tsv>
      * Exit code 0 when every row agrees and every invalid input fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAYEDGES.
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
       01  ARG-ANNULAR          PIC X(256).
       01  ARG-LEVY             PIC X(256).
       01  EOF-FLAG             PIC X VALUE "N".
       01  MODE-FLAG            PIC X VALUE "A".
       01  F-FUNC               PIC X(32).
       01  F-M1                 PIC X(16).
       01  F-M2                 PIC X(16).
       01  F-PAIR               PIC X(40).
       01  F-ARGS               PIC X(600).
       01  F-X                  PIC X(40).
       01  F-Y                  PIC X(40).
       01  F-TERMS              PIC X(16).
       01  F-INDEX              PIC X(8).
       01  F-ERROR              PIC X(64).
       01  F-O                  PIC X(40).
       01  F-SCALE              PIC X(40).
       01  F-K                  PIC X(40).
       01  F-DUMMY              PIC X(40).
       01  TOK                  PIC X(40) OCCURS 8.
       01  TMP                  PIC X(64).
       01  I                    PIC 9(4) COMP-5.
       01  A                    COMP-2 OCCURS 8.
       01  Y                    COMP-2 OCCURS 5.
       01  O-VAL                COMP-2.
       01  SCALE-VAL            COMP-2.
       01  K-VAL                COMP-2.
       01  EPS                  COMP-2.
       01  X-VAL                COMP-2.
       01  Y-VAL                COMP-2.
       01  IDX                  PIC 9(4) COMP-5.
       01  TERMS                PIC 9(9) COMP-5.
       01  STATUS-CODE          PIC S9(9) COMP-5.
       01  KIND                 PIC S9(9) COMP-5.
       01  WITHIN               PIC S9(9) COMP-5.
       01  KNOWN                PIC X.
       01  ROWS-CHECKED         PIC 9(9) VALUE 0.
       01  ROWS-FAILED          PIC 9(9) VALUE 0.
       01  ROWS-SKIPPED         PIC 9(9) VALUE 0.
       01  EDGE-NAME            PIC X(16).
       01  EDGE-CODE            PIC S9(9) COMP-5.
       01  EDGE-ARR.
           05  ED               PIC S9(9) COMP-5 OCCURS 2.
       01  SIZE-ARR.
           05  SZ               COMP-2 OCCURS 2.
       01  AT-ARR.
           05  AT-V             COMP-2 OCCURS 2.
       01  LOAD-ARR.
           05  LD               COMP-2 OCCURS 2.
       01  LOAD-AT-ARR.
           05  LA               COMP-2 OCCURS 2.
       01  BAD-A                COMP-2 VALUE -1.
       01  GOOD-A               COMP-2 VALUE 2.
       01  GOOD-B               COMP-2 VALUE 0.5.
       01  GOOD-Q               COMP-2 VALUE 1.
       01  GOOD-C               COMP-2 VALUE 1.
       01  ZERO-TERMS           PIC 9(9) COMP-5 VALUE 0.
       01  ONE-TERMS            PIC 9(9) COMP-5 VALUE 5.
       01  INVALID-FAILED       PIC 9(9) VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT FNAME FROM COMMAND-LINE
           UNSTRING FNAME DELIMITED BY SPACE INTO ARG-ANNULAR ARG-LEVY
           MOVE SPACES TO TMP
           STRING "2.220446049250313e-16" X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP EPS
           MOVE ARG-ANNULAR TO FNAME
           MOVE "A" TO MODE-FLAG
           PERFORM REPLAY-FILE
           MOVE ARG-LEVY TO FNAME
           MOVE "L" TO MODE-FLAG
           MOVE 1.0 TO EPS
           PERFORM REPLAY-FILE
           PERFORM INVALID-INPUTS
           DISPLAY "edges replay rows checked " ROWS-CHECKED
                   " failed " ROWS-FAILED " skipped " ROWS-SKIPPED
                   " invalid-input failures " INVALID-FAILED
           MOVE 0 TO RETURN-CODE
           IF ROWS-CHECKED = 0 OR ROWS-FAILED > 0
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
           IF MODE-FLAG = "A"
               UNSTRING CASE-LINE DELIMITED BY X"09" INTO F-FUNC
                   F-PAIR F-DUMMY F-ARGS F-INDEX F-ERROR F-O F-SCALE F-K
               UNSTRING F-PAIR DELIMITED BY "," INTO F-M1 F-M2
           ELSE
               UNSTRING CASE-LINE DELIMITED BY X"09" INTO F-FUNC
                   F-M1 F-M2 F-ARGS F-X F-Y F-TERMS F-INDEX F-O
                   F-SCALE
               MOVE "1e-10" TO F-K
           END-IF
           MOVE SPACES TO TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6)
               TOK(7) TOK(8)
           UNSTRING F-ARGS DELIMITED BY "," OR SPACE INTO
               TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6) TOK(7) TOK(8)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
               MOVE 0 TO A(I)
               IF TOK(I) NOT = SPACES
                   MOVE SPACES TO TMP
                   STRING TOK(I) DELIMITED BY SPACE X"00" INTO TMP
                   CALL "rm_cobol_strtod" USING TMP A(I)
               END-IF
           END-PERFORM
           COMPUTE IDX = FUNCTION NUMVAL(F-INDEX) + 1
           MOVE F-M1 TO EDGE-NAME
           PERFORM EDGE-TO-CODE
           MOVE EDGE-CODE TO ED(1)
           MOVE F-M2 TO EDGE-NAME
           PERFORM EDGE-TO-CODE
           MOVE EDGE-CODE TO ED(2)
           MOVE "Y" TO KNOWN
           IF MODE-FLAG = "A"
               PERFORM CALL-ANNULAR
           ELSE
               PERFORM CALL-LEVY
           END-IF
           IF KNOWN = "N"
               ADD 1 TO ROWS-SKIPPED
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO ROWS-CHECKED
           PERFORM CHECK-VALUE.

      * Annular codes: ss 0, clamped 1, guided 2, free 3.
      * Levy codes: ss 0, clamped 1, free 2.
       EDGE-TO-CODE.
           EVALUATE EDGE-NAME
           WHEN "ss"      MOVE 0 TO EDGE-CODE
           WHEN "clamped" MOVE 1 TO EDGE-CODE
           WHEN "guided"  MOVE 2 TO EDGE-CODE
           WHEN "free"
               IF MODE-FLAG = "A"
                   MOVE 3 TO EDGE-CODE
               ELSE
                   MOVE 2 TO EDGE-CODE
               END-IF
           WHEN OTHER     MOVE -1 TO EDGE-CODE
           END-EVALUATE.

       SET-PLATE.
           MOVE A(1) TO RM-PLATE-E
           MOVE A(2) TO RM-PLATE-H
           MOVE A(3) TO RM-PLATE-NU.

       CALL-ANNULAR.
           PERFORM SET-PLATE
           EVALUATE F-FUNC
           WHEN "annular_uniform_edges"
               CALL "rm_platesshells_annular_uniform_edges" USING
                   BY REFERENCE RM-PLATE EDGE-ARR
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY VALUE A(8)
                   BY REFERENCE RM-RESULT5 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-5
           WHEN "annular_ring"
               CALL "rm_platesshells_annular_ring" USING
                   BY REFERENCE RM-PLATE EDGE-ARR
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY VALUE A(7) BY VALUE A(8)
                   BY REFERENCE RM-RESULT5 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-5
           WHEN OTHER
               MOVE "N" TO KNOWN
           END-EVALUATE.

       CALL-LEVY.
           PERFORM SET-PLATE
           MOVE A(4) TO SZ(1)
           MOVE A(5) TO SZ(2)
           PERFORM READ-XY
           COMPUTE TERMS = FUNCTION NUMVAL(F-TERMS)
           EVALUATE F-FUNC
           WHEN "uniform"
               CALL "rm_platesshells_levy_edges_uniform" USING
                   BY REFERENCE RM-PLATE EDGE-ARR SIZE-ARR
                   BY VALUE A(6)
                   BY REFERENCE AT-ARR BY VALUE TERMS
                   BY REFERENCE RM-MOMENTS RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-M
           WHEN "hydrostatic"
               MOVE A(6) TO LD(1)
               MOVE A(7) TO LD(2)
               CALL "rm_platesshells_levy_edges_hydrostatic" USING
                   BY REFERENCE RM-PLATE EDGE-ARR SIZE-ARR LOAD-ARR
                   AT-ARR BY VALUE TERMS
                   BY REFERENCE RM-MOMENTS RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-M
           WHEN "point"
               MOVE A(7) TO LA(1)
               MOVE A(8) TO LA(2)
               CALL "rm_platesshells_levy_edges_point" USING
                   BY REFERENCE RM-PLATE EDGE-ARR SIZE-ARR
                   BY VALUE A(6)
                   BY REFERENCE LOAD-AT-ARR AT-ARR
                   BY VALUE TERMS
                   BY REFERENCE RM-MOMENTS RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-M
           WHEN OTHER
               MOVE "N" TO KNOWN
           END-EVALUATE.

       READ-XY.
           MOVE SPACES TO TMP
           STRING F-X DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP X-VAL
           MOVE SPACES TO TMP
           STRING F-Y DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP Y-VAL
           MOVE X-VAL TO AT-V(1)
           MOVE Y-VAL TO AT-V(2).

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
                   DISPLAY "FAIL " F-FUNC " " F-M1 " " F-M2
                           " index " F-INDEX " status " STATUS-CODE
               END-IF
           END-IF.

       TAKE-5.
           MOVE RM-R5-W TO Y(1)
           MOVE RM-R5-SLOPE TO Y(2)
           MOVE RM-R5-MR TO Y(3)
           MOVE RM-R5-MT TO Y(4)
           MOVE RM-R5-SHEAR TO Y(5).

       TAKE-M.
           MOVE RM-MO-W TO Y(1)
           MOVE RM-MO-MX TO Y(2)
           MOVE RM-MO-MY TO Y(3)
           MOVE RM-MO-MXY TO Y(4).

      * One invalid input per function: status must be not 0 and
      * the kind (status modulo 256) must be RM-INVALID-INPUT.
       INVALID-INPUTS.
           MOVE 30 TO RM-PLATE-E
           MOVE 1 TO RM-PLATE-H
           MOVE 0.3 TO RM-PLATE-NU
           MOVE 1 TO ED(1)
           MOVE 3 TO ED(2)
           CALL "rm_platesshells_annular_uniform_edges" USING
               BY REFERENCE RM-PLATE EDGE-ARR
               BY VALUE BAD-A BY VALUE GOOD-B BY VALUE GOOD-Q
               BY VALUE GOOD-B
               BY REFERENCE RM-RESULT5 RM-DETAIL
               RETURNING STATUS-CODE
           PERFORM EXPECT-INVALID
           CALL "rm_platesshells_annular_ring" USING
               BY REFERENCE RM-PLATE EDGE-ARR
               BY VALUE BAD-A BY VALUE GOOD-B BY VALUE GOOD-Q
               BY VALUE GOOD-C BY VALUE GOOD-B
               BY REFERENCE RM-RESULT5 RM-DETAIL
               RETURNING STATUS-CODE
           PERFORM EXPECT-INVALID
           MOVE 1 TO ED(1)
           MOVE 2 TO ED(2)
           MOVE 2 TO SZ(1)
           MOVE 3 TO SZ(2)
           MOVE 1 TO AT-V(1)
           MOVE 0 TO AT-V(2)
           MOVE 1 TO LD(1)
           MOVE 2 TO LD(2)
           MOVE 1 TO LA(1)
           MOVE 0 TO LA(2)
           CALL "rm_platesshells_levy_edges_uniform" USING
               BY REFERENCE RM-PLATE EDGE-ARR SIZE-ARR
               BY VALUE GOOD-Q
               BY REFERENCE AT-ARR BY VALUE ZERO-TERMS
               BY REFERENCE RM-MOMENTS RM-DETAIL
               RETURNING STATUS-CODE
           PERFORM EXPECT-INVALID
           CALL "rm_platesshells_levy_edges_hydrostatic" USING
               BY REFERENCE RM-PLATE EDGE-ARR SIZE-ARR LOAD-ARR
               AT-ARR BY VALUE ZERO-TERMS
               BY REFERENCE RM-MOMENTS RM-DETAIL
               RETURNING STATUS-CODE
           PERFORM EXPECT-INVALID
           CALL "rm_platesshells_levy_edges_point" USING
               BY REFERENCE RM-PLATE EDGE-ARR SIZE-ARR
               BY VALUE GOOD-Q
               BY REFERENCE LOAD-AT-ARR AT-ARR
               BY VALUE ZERO-TERMS
               BY REFERENCE RM-MOMENTS RM-DETAIL
               RETURNING STATUS-CODE
           PERFORM EXPECT-INVALID.

       EXPECT-INVALID.
           CALL "rm_platesshells_error_kind" USING
               BY VALUE STATUS-CODE RETURNING KIND
           IF STATUS-CODE = 0 OR KIND NOT = RM-INVALID-INPUT
               ADD 1 TO INVALID-FAILED
               DISPLAY "INVALID-INPUT NOT REJECTED status "
                       STATUS-CODE
           END-IF.
