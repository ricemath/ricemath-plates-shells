--  Series sums with a stop rule. Port of src/convergence.rs.
with Interfaces;
with Ricemath_Plates_Shells.Generic_Float;

generic
   type Real is digits <>;
   with package Math is new Generic_Float (Real);
   --  The term with index K, counted from 0. An exception goes to the caller.
   with function Term (K : Interfaces.Unsigned_32) return Real;
package Ricemath_Plates_Shells.Convergence with
    SPARK_Mode => Off --  Series sums use floating point arithmetic.
is
   type Sum_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Sum   : Real;
            Terms : Interfaces.Unsigned_32;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Method ST: add the terms; stop when |term| <= Rel_Tol * |sum|.
   --  Errors in order: rel_tol finite and > 0, max_terms >= 1, term finite,
   --  sum finite, then max_terms when no stop rule holds.
   function Series_Sum_St
     (Max_Terms : Interfaces.Unsigned_32; Rel_Tol : Real) return Sum_Result;

   --  Method A2: Aitken delta-squared on the last three partial sums; stop
   --  when two successive extrapolated values agree to Rel_Tol.
   --  Errors in order: rel_tol finite and > 0, max_terms >= 3, term finite,
   --  sum finite, extrapolated sum finite, then max_terms.
   function Series_Sum_Aitken
     (Max_Terms : Interfaces.Unsigned_32; Rel_Tol : Real) return Sum_Result;
end Ricemath_Plates_Shells.Convergence;
