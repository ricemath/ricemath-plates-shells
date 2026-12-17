      * Example: a bad input gives a status, and the program goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMPSCODE.
       COPY RMPSDET.
       COPY RMPSRES.
       01  STATUS-CODE   PIC S9(9) COMP-5.
       01  KIND          PIC S9(9) COMP-5.
       01  PRESSURE      COMP-2 VALUE 1000000.
       01  RADIUS        COMP-2 VALUE 2.
       01  BAD-RADIUS    COMP-2 VALUE -2.
       01  HOOP-OUT      PIC -9(9).99.
       PROCEDURE DIVISION.
           CALL "rm_platesshells_sphere_pressure" USING
               BY VALUE PRESSURE BY VALUE RADIUS
               BY REFERENCE RM-RESULT2 RM-DETAIL
               RETURNING STATUS-CODE
           MOVE RM-R2-N-HOOP TO HOOP-OUT
           DISPLAY "status " STATUS-CODE " hoop " HOOP-OUT
           CALL "rm_platesshells_sphere_pressure" USING
               BY VALUE PRESSURE BY VALUE BAD-RADIUS
               BY REFERENCE RM-RESULT2 RM-DETAIL
               RETURNING STATUS-CODE
           CALL "rm_platesshells_error_kind" USING
               BY VALUE STATUS-CODE RETURNING KIND
           DISPLAY "status " STATUS-CODE " kind " KIND
               " field " FUNCTION TRIM(RM-DETAIL-FIELD)
           MOVE 0 TO RETURN-CODE
           STOP RUN.
