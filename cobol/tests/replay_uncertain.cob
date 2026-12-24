      * Replay of tests/data/uncertain_reference.tsv through the
      * _propagate functions of the C library, called with CALL from
      * COBOL (the copybook RMPSUNC). It checks value, gradient and
      * std_dev of each row, then the negative std_dev error and the
      * near_limit note. It fails when a function in scope has no row
      * called (no uncertain form that the copybook can call).
      * The function plate (Plate::new) has no C entry: its rows are
      * counted as skipped.
      * Usage: replay_uncertain <uncertain_reference.tsv>
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAYUNC.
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
       COPY RMPSUNC.
       01  FNAME                PIC X(256).
       01  EOF-FLAG             PIC X VALUE "N".
       01  F-FUNC               PIC X(32).
       01  F-METHOD             PIC X(16).
       01  F-ARGS               PIC X(600).
       01  F-SDS                PIC X(600).
       01  F-INDEX              PIC X(8).
       01  F-VALUE              PIC X(80).
       01  F-GRAD               PIC X(900).
       01  F-STD                PIC X(80).
       01  TOK                  PIC X(80) OCCURS 8.
       01  TMP                  PIC X(96).
       01  I                    PIC 9(4) COMP-5.
       01  NIN                  PIC 9(4) COMP-5.
       01  NOUT                 PIC 9(4) COMP-5.
       01  IDX                  PIC 9(4) COMP-5.
       01  GPOS                 PIC 9(4) COMP-5.
       01  EDGE-CODE            PIC S9(9) COMP-5.
       01  HAS-EDGE             PIC X.
       01  STATUS-CODE          PIC S9(9) COMP-5.
       01  FUNC-ID              PIC 9(4) COMP-5.
       01  O-VAL                COMP-2.
       01  SCALE-VAL            COMP-2.
       01  K-VAL                COMP-2.
       01  EPS                  COMP-2.
       01  WITHIN               PIC S9(9) COMP-5.
       01  WITHIN-Y             COMP-2.
       01  ABS-O                COMP-2.
       01  ROWS-CHECKED         PIC 9(9) VALUE 0.
       01  ROWS-FAILED          PIC 9(9) VALUE 0.
       01  ROWS-SKIPPED         PIC 9(9) VALUE 0.
       01  MISSING              PIC 9(4) VALUE 0.
       01  BAD-FLAG             PIC 9(4) VALUE 0.
      * The in-scope functions of docs/uncertainty-scope.md.
       01  SCOPE-NAMES.
           05  FILLER PIC X(32) VALUE "annular_inner_load".
           05  FILLER PIC X(32) VALUE "annular_uniform".
           05  FILLER PIC X(32) VALUE "circular_uniform".
           05  FILLER PIC X(32) VALUE "circular_patch".
           05  FILLER PIC X(32) VALUE "circular_point".
           05  FILLER PIC X(32) VALUE "conical_roof_weight".
           05  FILLER PIC X(32) VALUE "spherical_dome_snow".
           05  FILLER PIC X(32) VALUE "spherical_dome_weight".
           05  FILLER PIC X(32) VALUE "cone_pressure".
           05  FILLER PIC X(32) VALUE "cylinder_pressure".
           05  FILLER PIC X(32) VALUE "ellipsoid_pressure".
           05  FILLER PIC X(32) VALUE "sphere_pressure".
           05  FILLER PIC X(32) VALUE "torus_pressure".
       01  SCOPE-TAB REDEFINES SCOPE-NAMES.
           05  SCOPE-NAME           PIC X(32) OCCURS 13.
       01  SCOPE-ROWS.
           05  SCOPE-N              PIC 9(9) OCCURS 13 VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           ACCEPT FNAME FROM COMMAND-LINE
           MOVE SPACES TO TMP
           STRING "2.220446049250313e-16" X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP EPS
           MOVE 1000000 TO K-VAL
           PERFORM REPLAY-FILE
           PERFORM CHECK-SCOPE
           PERFORM BAD-STD-DEV
           PERFORM NEAR-LIMIT
           DISPLAY "uncertain replay rows checked " ROWS-CHECKED
                   " failed " ROWS-FAILED " skipped " ROWS-SKIPPED
                   " missing functions " MISSING
                   " other failures " BAD-FLAG
           MOVE 0 TO RETURN-CODE
           IF ROWS-CHECKED = 0 OR ROWS-FAILED > 0 OR MISSING > 0
               OR BAD-FLAG > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       REPLAY-FILE.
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
               F-METHOD F-ARGS F-SDS F-INDEX F-VALUE F-GRAD F-STD
           MOVE 0 TO FUNC-ID
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 13
               IF SCOPE-NAME(I) = F-FUNC
                   MOVE I TO FUNC-ID
               END-IF
           END-PERFORM
           IF FUNC-ID = 0
               ADD 1 TO ROWS-SKIPPED
               EXIT PARAGRAPH
           END-IF
           PERFORM LOAD-INPUTS
           COMPUTE IDX = FUNCTION NUMVAL(F-INDEX) + 1
           PERFORM CALL-FUNC
           IF STATUS-CODE NOT = 0
               ADD 1 TO ROWS-FAILED
               DISPLAY "status " STATUS-CODE " for " F-FUNC
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO SCOPE-N(FUNC-ID)
           ADD 1 TO ROWS-CHECKED
           PERFORM CHECK-ROW.

       LOAD-INPUTS.
           MOVE SPACES TO TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6)
               TOK(7) TOK(8)
           UNSTRING F-ARGS DELIMITED BY "," OR SPACE INTO
               TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6) TOK(7) TOK(8)
           MOVE 0 TO NIN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
               MOVE 0 TO RM-IN-VAL-U(I)
               IF TOK(I) NOT = SPACES
                   ADD 1 TO NIN
                   MOVE SPACES TO TMP
                   STRING TOK(I) DELIMITED BY SPACE X"00" INTO TMP
                   CALL "rm_cobol_strtod" USING TMP RM-IN-VAL-U(I)
               END-IF
           END-PERFORM
           MOVE SPACES TO TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6)
               TOK(7) TOK(8)
           UNSTRING F-SDS DELIMITED BY "," OR SPACE INTO
               TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6) TOK(7) TOK(8)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
               MOVE 0 TO RM-IN-SD-U(I)
               IF TOK(I) NOT = SPACES
                   MOVE SPACES TO TMP
                   STRING TOK(I) DELIMITED BY SPACE X"00" INTO TMP
                   CALL "rm_cobol_strtod" USING TMP RM-IN-SD-U(I)
               END-IF
           END-PERFORM
           MOVE "N" TO HAS-EDGE
           EVALUATE F-METHOD(1:7)
           WHEN "ss     "  MOVE 0 TO EDGE-CODE
                           MOVE "Y" TO HAS-EDGE
           WHEN "clamped"  MOVE 1 TO EDGE-CODE
                           MOVE "Y" TO HAS-EDGE
           END-EVALUATE.

      * NOUT is 5 for the plate functions and 2 for the shells.
       CALL-FUNC.
           MOVE 2 TO NOUT
           IF HAS-EDGE = "Y"
               MOVE 5 TO NOUT
           END-IF
           EVALUATE FUNC-ID
           WHEN 1
               PERFORM CALL-ANNULAR-INNER
           WHEN 2
               PERFORM CALL-ANNULAR-UNIFORM
           WHEN 3
               PERFORM CALL-CIRCULAR-UNIFORM
           WHEN 4
               PERFORM CALL-CIRCULAR-PATCH
           WHEN 5
               PERFORM CALL-CIRCULAR-POINT
           WHEN 6
               PERFORM CALL-CONICAL-ROOF
           WHEN 7
               PERFORM CALL-DOME-SNOW
           WHEN 8
               PERFORM CALL-DOME-WEIGHT
           WHEN 9
               PERFORM CALL-CONE
           WHEN 10
               PERFORM CALL-CYLINDER
           WHEN 11
               PERFORM CALL-ELLIPSOID
           WHEN 12
               PERFORM CALL-SPHERE
           WHEN 13
               PERFORM CALL-TORUS
           END-EVALUATE.

       CALL-ANNULAR-INNER.
           CALL "rm_platesshells_annular_inner_load_propagate" USING
               BY VALUE EDGE-CODE
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-ANNULAR-UNIFORM.
           CALL "rm_platesshells_annular_uniform_propagate" USING
               BY VALUE EDGE-CODE
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-CIRCULAR-UNIFORM.
           CALL "rm_platesshells_circular_uniform_propagate" USING
               BY VALUE EDGE-CODE
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-CIRCULAR-PATCH.
           CALL "rm_platesshells_circular_patch_propagate" USING
               BY VALUE EDGE-CODE
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-CIRCULAR-POINT.
           CALL "rm_platesshells_circular_point_propagate" USING
               BY VALUE EDGE-CODE
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-CONICAL-ROOF.
           CALL "rm_platesshells_conical_roof_weight_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-DOME-SNOW.
           CALL "rm_platesshells_spherical_dome_snow_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-DOME-WEIGHT.
           CALL "rm_platesshells_spherical_dome_weight_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-CONE.
           CALL "rm_platesshells_cone_pressure_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-CYLINDER.
           CALL "rm_platesshells_cylinder_pressure_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-ELLIPSOID.
           CALL "rm_platesshells_ellipsoid_pressure_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-SPHERE.
           CALL "rm_platesshells_sphere_pressure_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.

       CALL-TORUS.
           CALL "rm_platesshells_torus_pressure_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U RM-OUT-GRAD-U RM-DETAIL
               RETURNING STATUS-CODE.


      * Value, std_dev and the gradient of the output IDX against the
      * row. NIN is the full input count of the row.
       CHECK-ROW.
           MOVE 0 TO WITHIN
           MOVE SPACES TO TMP
           STRING F-VALUE DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP O-VAL
           MOVE RM-OUT-VAL-U(IDX) TO SCALE-VAL
           PERFORM COMPARE
           MOVE SPACES TO TMP
           STRING F-STD DELIMITED BY SPACE X"00" INTO TMP
           CALL "rm_cobol_strtod" USING TMP O-VAL
           MOVE RM-OUT-SD-U(IDX) TO SCALE-VAL
           PERFORM COMPARE
           MOVE SPACES TO TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6)
               TOK(7) TOK(8)
           UNSTRING F-GRAD DELIMITED BY "," OR SPACE INTO
               TOK(1) TOK(2) TOK(3) TOK(4) TOK(5) TOK(6) TOK(7) TOK(8)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NIN
               MOVE SPACES TO TMP
               STRING TOK(I) DELIMITED BY SPACE X"00" INTO TMP
               CALL "rm_cobol_strtod" USING TMP O-VAL
               COMPUTE GPOS = (IDX - 1) * NIN + I
               MOVE RM-OUT-GR-U(GPOS) TO SCALE-VAL
               PERFORM COMPARE
           END-PERFORM.

      * SCALE-VAL holds the actual number; O-VAL the expected one.
      * The bound is 1e6 eps of the expected size (the reference rule).
       COMPARE.
           MOVE SCALE-VAL TO WITHIN-Y
           IF O-VAL < 0
               COMPUTE ABS-O = 0 - O-VAL
           ELSE
               MOVE O-VAL TO ABS-O
           END-IF
           CALL "rm_cobol_within" USING WITHIN-Y O-VAL ABS-O K-VAL
               EPS WITHIN
           IF WITHIN = 0
               ADD 1 TO ROWS-FAILED
               DISPLAY "mismatch " F-FUNC " " F-METHOD " output " IDX
                   " input " I
           END-IF.

      * Every function in scope needs at least one called row.
       CHECK-SCOPE.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 13
               IF SCOPE-N(I) = 0
                   ADD 1 TO MISSING
                   DISPLAY "no uncertain form called for "
                       SCOPE-NAME(I)
               END-IF
           END-PERFORM.

       BAD-STD-DEV.
           MOVE 3 TO RM-IN-VAL-U(1)
           MOVE 2 TO RM-IN-VAL-U(2)
           MOVE 0.1 TO RM-IN-SD-U(1)
           MOVE -0.1 TO RM-IN-SD-U(2)
           PERFORM CALL-SPHERE
           IF FUNCTION MOD(STATUS-CODE, 256) NOT = RM-BAD-STD-DEV-U
               ADD 1 TO BAD-FLAG
               DISPLAY "negative std_dev gave status " STATUS-CODE
           END-IF.

       NEAR-LIMIT.
           MOVE 0.1 TO RM-IN-SD-U(1)
           MOVE 1.5 TO RM-IN-SD-U(2)
           PERFORM CALL-SPHERE
           IF STATUS-CODE NOT = 0
               OR FUNCTION MOD(RM-OUT-NOTE-N-U(1), 256)
                   NOT = RM-NOTE-NEAR-LIMIT-U
               ADD 1 TO BAD-FLAG
               DISPLAY "near_limit status " STATUS-CODE " note "
                   RM-OUT-NOTE-N-U(1)
           END-IF.
