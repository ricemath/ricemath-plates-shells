      * Numbers with an uncertainty (optional). A program without
      * uncertainty does not copy this file.
      * One measured number is a value and a std_dev. Fill the input
      * tables in the order of the plain function (a plate gives e, h,
      * nu first), then CALL the C function with the ending _propagate:
      * COBOL passes the arrays by reference. Read the note of each
      * output: 0 is nothing to report. Otherwise it is kind + 256 *
      * (input position + 1): kind 1 near_limit (the result is valid),
      * kind 2 unavailable (value and std_dev are NaN). A note still
      * gives status 0. Get its text with the call
      * rm_platesshells_note_text (see example_u.cob).
       01  RM-UNC-CODES-U.
           05  RM-BAD-STD-DEV-U       PIC S9(9) COMP-5 VALUE 5.
           05  RM-BAD-CORRELATION-U   PIC S9(9) COMP-5 VALUE 6.
           05  RM-UNAVAILABLE-U       PIC S9(9) COMP-5 VALUE 7.
           05  RM-NOTE-NEAR-LIMIT-U   PIC S9(9) COMP-5 VALUE 1.
           05  RM-NOTE-UNAVAILABLE-U  PIC S9(9) COMP-5 VALUE 2.
       01  RM-IN-VALUE-U.
           05  RM-IN-VAL-U     COMP-2 OCCURS 8.
       01  RM-IN-STD-DEV-U.
           05  RM-IN-SD-U      COMP-2 OCCURS 8.
       01  RM-OUT-VALUE-U.
           05  RM-OUT-VAL-U    COMP-2 OCCURS 5.
       01  RM-OUT-STD-DEV-U.
           05  RM-OUT-SD-U     COMP-2 OCCURS 5.
       01  RM-OUT-NOTE-U.
           05  RM-OUT-NOTE-N-U PIC S9(9) COMP-5 OCCURS 5.
      * Gradient: outputs x inputs, row-major (at most 5 x 8).
       01  RM-OUT-GRAD-U.
           05  RM-OUT-GR-U     COMP-2 OCCURS 40.
      * Pointer to the static note text.
       01  RM-NOTE-PTR-U       USAGE POINTER.
      * A null pointer for the optional corr and out_grad arguments.
       01  RM-NULL-U           USAGE POINTER VALUE NULL.
