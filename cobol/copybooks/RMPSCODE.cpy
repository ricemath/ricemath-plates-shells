      * Status codes and constants of ricemath_platesshells.h.
      * A status is 0, or kind + 256 * (position + 1).
       01  RM-STATUS-CODES.
           05  RM-OK                PIC S9(9) COMP-5 VALUE 0.
           05  RM-INVALID-INPUT     PIC S9(9) COMP-5 VALUE 1.
           05  RM-NULL-POINTER      PIC S9(9) COMP-5 VALUE 2.
           05  RM-PANIC             PIC S9(9) COMP-5 VALUE 3.
           05  RM-UNKNOWN-ERROR     PIC S9(9) COMP-5 VALUE 4.
       01  RM-DETAIL-BITS.
           05  RM-DETAIL-EXPECTED       PIC 9(9) COMP-5 VALUE 1.
           05  RM-DETAIL-FOUND          PIC 9(9) COMP-5 VALUE 2.
           05  RM-DETAIL-INDEX          PIC 9(9) COMP-5 VALUE 4.
           05  RM-DETAIL-EXPECTED-VALUE PIC 9(9) COMP-5 VALUE 8.
           05  RM-DETAIL-FOUND-VALUE    PIC 9(9) COMP-5 VALUE 16.
       01  RM-EDGES.
           05  RM-EDGE-SIMPLY-SUPPORTED PIC S9(9) COMP-5 VALUE 0.
           05  RM-EDGE-CLAMPED          PIC S9(9) COMP-5 VALUE 1.
