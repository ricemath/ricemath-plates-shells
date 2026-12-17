      * Replay of the fixture rows (tests/fixtures/cases.tsv) through
      * the C library, called with CALL from COBOL.
      * Usage: replay <cases.tsv>. Exit code 0 when every row agrees.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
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
       01  F-METHOD             PIC X(8).
       01  F-LABEL              PIC X(32).
       01  F-ARGS               PIC X(600).
       01  F-INDEX              PIC X(8).
       01  F-ERROR              PIC X(64).
       01  F-O                  PIC X(40).
       01  F-SCALE              PIC X(40).
       01  F-K                  PIC X(40).
       01  TOK                  PIC X(40) OCCURS 13.
       01  TMP                  PIC X(64).
       01  I                    PIC 9(4) COMP-5.
       01  A                    COMP-2 OCCURS 13.
       01  Y                    COMP-2 OCCURS 5.
       01  O-VAL                COMP-2.
       01  SCALE-VAL            COMP-2.
       01  K-VAL                COMP-2.
       01  EPS                  COMP-2.
       01  IDX                  PIC 9(4) COMP-5.
       01  EDGE                 PIC S9(9) COMP-5.
       01  TERMS                PIC 9(9) COMP-5.
       01  STATUS-CODE          PIC S9(9) COMP-5.
       01  WITHIN               PIC S9(9) COMP-5.
       01  KNOWN                PIC X.
       01  ROWS-CHECKED         PIC 9(9) VALUE 0.
       01  ROWS-FAILED          PIC 9(9) VALUE 0.
       01  ROWS-SKIPPED         PIC 9(9) VALUE 0.
       01  SIZE-ARR.
           05  SZ               COMP-2 OCCURS 2.
       01  AT-ARR.
           05  AT-V             COMP-2 OCCURS 2.
       01  LOADS-ARR.
           05  LD               COMP-2 OCCURS 2.
       01  PATCH-ARR.
           05  PT               COMP-2 OCCURS 4.
       01  FNAME-ARG            PIC X(256).
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT FNAME FROM COMMAND-LINE
           MOVE SPACES TO TMP
           STRING "2.220446049250313e-16" X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP EPS
           OPEN INPUT CASES
           PERFORM UNTIL EOF-FLAG = "Y"
               READ CASES
                   AT END MOVE "Y" TO EOF-FLAG
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE CASES
           DISPLAY "replay rows checked " ROWS-CHECKED
                   " failed " ROWS-FAILED " skipped " ROWS-SKIPPED
           IF ROWS-CHECKED = 0 OR ROWS-FAILED > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       ONE-ROW.
           IF CASE-LINE(1:1) = "#" OR CASE-LINE(1:8) = "function"
               EXIT PARAGRAPH
           END-IF
           UNSTRING CASE-LINE DELIMITED BY X"09" INTO F-FUNC F-METHOD
               F-LABEL F-ARGS F-INDEX F-ERROR F-O F-SCALE F-K
           MOVE SPACES TO TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6)
               TOK(7) TOK(8) TOK(9) TOK(10) TOK(11) TOK(12) TOK(13)
           UNSTRING F-ARGS DELIMITED BY "," OR SPACE INTO
               TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6) TOK(7)
               TOK(8) TOK(9) TOK(10) TOK(11) TOK(12) TOK(13)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 13
               MOVE 0 TO A(I)
               IF TOK(I) NOT = SPACES
                   MOVE SPACES TO TMP
                   STRING TOK(I) DELIMITED BY SPACE X"00" INTO TMP
                   CALL "rm_cobol_strtod" USING TMP A(I)
               END-IF
           END-PERFORM
           COMPUTE IDX = FUNCTION NUMVAL(F-INDEX) + 1
           IF F-METHOD = "ss"
               MOVE 0 TO EDGE
           ELSE
               MOVE 1 TO EDGE
           END-IF
           IF A(13) < 0 OR A(9) < 0 OR A(11) < 0
               CONTINUE
           END-IF
           MOVE "Y" TO KNOWN
           PERFORM CALL-FUNCTION
           IF KNOWN = "N"
               ADD 1 TO ROWS-SKIPPED
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO ROWS-CHECKED
           IF F-ERROR NOT = "-"
               IF STATUS-CODE = 0
                   PERFORM FAIL-ROW
               END-IF
           ELSE
               PERFORM CHECK-VALUE
           END-IF.

       CHECK-VALUE.
           MOVE SPACES TO TMP
           STRING F-O DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP O-VAL
           MOVE SPACES TO TMP
           STRING F-SCALE DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol-strtod" USING TMP SCALE-VAL
           MOVE SPACES TO TMP
           STRING F-K DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP K-VAL
           MOVE 0 TO WITHIN
           IF STATUS-CODE = 0
               CALL "rm_cobol_within" USING Y(IDX) O-VAL SCALE-VAL
                   K-VAL EPS WITHIN
           END-IF
           IF WITHIN NOT = 1
               PERFORM FAIL-ROW
           END-IF.

       FAIL-ROW.
           ADD 1 TO ROWS-FAILED
           IF ROWS-FAILED < 20
               DISPLAY "FAIL " F-FUNC " " F-METHOD " " F-LABEL
                       " status " STATUS-CODE
           END-IF.

       TO-TERMS.
           IF A(I) < 0 OR A(I) > 4000000000
               MOVE 0 TO TERMS
           ELSE
               COMPUTE TERMS = A(I)
           END-IF.

       SET-PLATE.
           MOVE A(1) TO RM-PLATE-E
           MOVE A(2) TO RM-PLATE-H
           MOVE A(3) TO RM-PLATE-NU.

       CALL-FUNCTION.
           PERFORM SET-PLATE
           MOVE A(4) TO SZ(1)
           MOVE A(5) TO SZ(2)
           EVALUATE F-FUNC
           WHEN "circular_uniform"
               CALL "rm_platesshells_circular_uniform" USING
                   BY REFERENCE RM-PLATE BY VALUE EDGE
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE RM-RESULT5 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-5
           WHEN "circular_point"
               CALL "rm_platesshells_circular_point" USING
                   BY REFERENCE RM-PLATE BY VALUE EDGE
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY REFERENCE RM-RESULT5 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-5
           WHEN "circular_patch"
               CALL "rm_platesshells_circular_patch" USING
                   BY REFERENCE RM-PLATE BY VALUE EDGE
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY VALUE A(7)
                   BY REFERENCE RM-RESULT5 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-5
           WHEN "annular_uniform"
               CALL "rm_platesshells_annular_uniform" USING
                   BY REFERENCE RM-PLATE BY VALUE EDGE
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY VALUE A(7)
                   BY REFERENCE RM-RESULT5 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-5
           WHEN "annular_inner_load"
               CALL "rm_platesshells_annular_inner_load" USING
                   BY REFERENCE RM-PLATE BY VALUE EDGE
                   BY VALUE A(4) BY VALUE A(5) BY VALUE A(6)
                   BY VALUE A(7)
                   BY REFERENCE RM-RESULT5 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-5
           WHEN "cylinder_edge"
               MOVE A(5) TO LD(1)
               MOVE A(6) TO LD(2)
               CALL "rm_platesshells_cylinder_edge" USING
                   BY REFERENCE RM-PLATE BY VALUE A(4)
                   BY REFERENCE LOADS-ARR BY VALUE A(7)
                   BY REFERENCE RM-RESULT4 RM-DETAIL
                   RETURNING STATUS-CODE
               MOVE RM-R4-W TO Y(1)
               MOVE RM-R4-SLOPE TO Y(2)
               MOVE RM-R4-MX TO Y(3)
               MOVE RM-R4-QX TO Y(4)
           WHEN "spherical_dome_weight"
               CALL "rm_platesshells_spherical_dome_weight" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY REFERENCE RM-RESULT2 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-2
           WHEN "spherical_dome_snow"
               CALL "rm_platesshells_spherical_dome_snow" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY REFERENCE RM-RESULT2 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-2
           WHEN "conical_roof_weight"
               CALL "rm_platesshells_conical_roof_weight" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY REFERENCE RM-RESULT2 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-2
           WHEN "sphere_pressure"
               CALL "rm_platesshells_sphere_pressure" USING
                   BY VALUE A(1) BY VALUE A(2)
                   BY REFERENCE RM-RESULT2 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-2
           WHEN "cylinder_pressure"
               CALL "rm_platesshells_cylinder_pressure" USING
                   BY VALUE A(1) BY VALUE A(2)
                   BY REFERENCE RM-RESULT2 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-2
           WHEN "cone_pressure"
               CALL "rm_platesshells_cone_pressure" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY REFERENCE RM-RESULT2 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-2
           WHEN "ellipsoid_pressure"
               CALL "rm_platesshells_ellipsoid_pressure" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4)
                   BY REFERENCE RM-RESULT2 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-2
           WHEN "torus_pressure"
               CALL "rm_platesshells_torus_pressure" USING
                   BY VALUE A(1) BY VALUE A(2) BY VALUE A(3)
                   BY VALUE A(4)
                   BY REFERENCE RM-RESULT2 RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-2
           WHEN "levy_simply_supported"
               MOVE A(7) TO AT-V(1)
               MOVE A(8) TO AT-V(2)
               MOVE 9 TO I
               PERFORM TO-TERMS
               CALL "rm_platesshells_levy_simply_supported" USING
                   BY REFERENCE RM-PLATE SIZE-ARR BY VALUE A(6)
                   BY REFERENCE AT-ARR BY VALUE TERMS
                   BY REFERENCE RM-MOMENTS RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-M
           WHEN "levy_clamped"
               MOVE A(7) TO AT-V(1)
               MOVE A(8) TO AT-V(2)
               MOVE 9 TO I
               PERFORM TO-TERMS
               CALL "rm_platesshells_levy_clamped" USING
                   BY REFERENCE RM-PLATE SIZE-ARR BY VALUE A(6)
                   BY REFERENCE AT-ARR BY VALUE TERMS
                   BY REFERENCE RM-MOMENTS RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-M
           WHEN "navier_uniform"
               MOVE A(7) TO AT-V(1)
               MOVE A(8) TO AT-V(2)
               MOVE 9 TO I
               PERFORM TO-TERMS
               CALL "rm_platesshells_navier_uniform" USING
                   BY REFERENCE RM-PLATE SIZE-ARR BY VALUE A(6)
                   BY REFERENCE AT-ARR BY VALUE TERMS
                   BY REFERENCE RM-MOMENTS RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-M
           WHEN "navier_patch"
               MOVE A(7) TO PT(1)
               MOVE A(8) TO PT(2)
               MOVE A(9) TO PT(3)
               MOVE A(10) TO PT(4)
               MOVE A(11) TO AT-V(1)
               MOVE A(12) TO AT-V(2)
               MOVE 13 TO I
               PERFORM TO-TERMS
               CALL "rm_platesshells_navier_patch" USING
                   BY REFERENCE RM-PLATE SIZE-ARR BY VALUE A(6)
                   BY REFERENCE PATCH-ARR AT-ARR BY VALUE TERMS
                   BY REFERENCE RM-MOMENTS RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-M
           WHEN "navier_point"
               MOVE A(7) TO PT(1)
               MOVE A(8) TO PT(2)
               MOVE A(9) TO AT-V(1)
               MOVE A(10) TO AT-V(2)
               MOVE 11 TO I
               PERFORM TO-TERMS
               CALL "rm_platesshells_navier_point" USING
                   BY REFERENCE RM-PLATE SIZE-ARR BY VALUE A(6)
                   BY REFERENCE PATCH-ARR AT-ARR BY VALUE TERMS
                   BY REFERENCE RM-MOMENTS RM-DETAIL
                   RETURNING STATUS-CODE
               PERFORM TAKE-M
           WHEN OTHER
               MOVE "N" TO KNOWN
           END-EVALUATE.

       TAKE-5.
           MOVE RM-R5-W TO Y(1)
           MOVE RM-R5-SLOPE TO Y(2)
           MOVE RM-R5-MR TO Y(3)
           MOVE RM-R5-MT TO Y(4)
           MOVE RM-R5-SHEAR TO Y(5).

       TAKE-2.
           MOVE RM-R2-N-MERIDIAN TO Y(1)
           MOVE RM-R2-N-HOOP TO Y(2).

       TAKE-M.
           MOVE RM-MO-W TO Y(1)
           MOVE RM-MO-MX TO Y(2)
           MOVE RM-MO-MY TO Y(3)
           MOVE RM-MO-MXY TO Y(4).
