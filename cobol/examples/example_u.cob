      * Plain call, then the call with uncertainty, of sphere_pressure,
      * then a near_limit note read with its text.
      * The plain call comes first and does not change.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLEU.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMPSCODE.
       COPY RMPSDET.
       COPY RMPSRES.
       COPY RMPSUNC.
       01  STATUS-CODE   PIC S9(9) COMP-5.
       01  PRESSURE      COMP-2 VALUE 1000000.
       01  RADIUS        COMP-2 VALUE 2.
       01  HOOP-OUT      PIC -9(9).99.
       01  SD-OUT        PIC -9(9).9999.
       01  NOTE-OUT      PIC 9(9).
       01  NOTE-TEXT     PIC X(200).
       LINKAGE SECTION.
       01  NOTE-C-TEXT   PIC X(200).
       PROCEDURE DIVISION.
           CALL "rm_platesshells_sphere_pressure" USING
               BY VALUE PRESSURE BY VALUE RADIUS
               BY REFERENCE RM-RESULT2 RM-DETAIL
               RETURNING STATUS-CODE
           MOVE RM-R2-N-HOOP TO HOOP-OUT
           DISPLAY "plain status " STATUS-CODE " hoop " HOOP-OUT
      * With uncertainty: one (value, std_dev) pair for each input.
           MOVE PRESSURE TO RM-IN-VAL-U(1)
           MOVE 1000 TO RM-IN-SD-U(1)
           MOVE RADIUS TO RM-IN-VAL-U(2)
           MOVE 0.01 TO RM-IN-SD-U(2)
           PERFORM CALL-SPHERE-U
           MOVE RM-OUT-VAL-U(2) TO HOOP-OUT
           MOVE RM-OUT-SD-U(2) TO SD-OUT
           MOVE RM-OUT-NOTE-N-U(2) TO NOTE-OUT
           DISPLAY "uncertain status " STATUS-CODE " hoop " HOOP-OUT
               " std_dev " SD-OUT " note " NOTE-OUT
           IF STATUS-CODE NOT = 0 OR RM-OUT-NOTE-N-U(2) NOT = 0
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
      * A radius std_dev of 1.5: the nominal value minus 2 std_dev is not
      * positive, so the call gives status 0 and a near_limit note.
           MOVE 1.5 TO RM-IN-SD-U(2)
           PERFORM CALL-SPHERE-U
           IF STATUS-CODE NOT = 0
               OR RM-OUT-NOTE-N-U(1) = 0
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           CALL "rm_platesshells_note_text" USING
               BY VALUE RM-OUT-NOTE-N-U(1)
               RETURNING RM-NOTE-PTR-U
           SET ADDRESS OF NOTE-C-TEXT TO RM-NOTE-PTR-U
           MOVE SPACES TO NOTE-TEXT
           UNSTRING NOTE-C-TEXT DELIMITED BY X"00" INTO NOTE-TEXT
           MOVE RM-OUT-NOTE-N-U(1) TO NOTE-OUT
           DISPLAY "near_limit status " STATUS-CODE " note " NOTE-OUT
               " " FUNCTION TRIM(NOTE-TEXT)
           STOP RUN.

       CALL-SPHERE-U.
           CALL "rm_platesshells_sphere_pressure_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-DETAIL
               RETURNING STATUS-CODE.
