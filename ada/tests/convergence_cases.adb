with Ada.Numerics;
with Ada.Unchecked_Conversion;
with AUnit.Assertions; use AUnit.Assertions;
with Interfaces; use type Interfaces.Unsigned_32;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Convergence;
with Ricemath_Plates_Shells.Generic_Float;

package body Convergence_Cases is
   package Math is new Ricemath_Plates_Shells.Generic_Float (Real);

   function Cast is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   Nan_Value : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
   Inf_Value : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
   Pi_Over_4 : constant Real := Real (Ada.Numerics.Pi / 4.0);
   Basel_Sum : constant Real := Real (Ada.Numerics.Pi * Ada.Numerics.Pi / 6.0);

   function Geometric (K : Interfaces.Unsigned_32) return Real
   is (0.5**Natural (K));
   function Basel (K : Interfaces.Unsigned_32) return Real
   is ((1.0 / (Real (K) + 1.0)) / (Real (K) + 1.0));
   function Leibniz (K : Interfaces.Unsigned_32) return Real
   is (if K mod 2 = 0 then 1.0 / (2.0 * Real (K) + 1.0)
       else -1.0 / (2.0 * Real (K) + 1.0));
   function Harmonic (K : Interfaces.Unsigned_32) return Real
   is (1.0 / (Real (K) + 1.0));
   function Growing (K : Interfaces.Unsigned_32) return Real
   is ((if K mod 2 = 0 then 1.0 else -1.0) * 2.0**Natural (K));
   function Nan_At_3 (K : Interfaces.Unsigned_32) return Real
   is (if K = 3 then Nan_Value else 1.0);
   function Infinite (K : Interfaces.Unsigned_32) return Real
   is (Inf_Value + 0.0 * Real (K));
   function Raises (K : Interfaces.Unsigned_32) return Real is
   begin
      if K = 2 then
         raise Program_Error with "term";
      end if;
      return 1.0;
   end Raises;

   package Geo is new Ricemath_Plates_Shells.Convergence (Real, Math, Geometric);
   package Bas is new Ricemath_Plates_Shells.Convergence (Real, Math, Basel);
   package Lei is new Ricemath_Plates_Shells.Convergence (Real, Math, Leibniz);
   package Har is new Ricemath_Plates_Shells.Convergence (Real, Math, Harmonic);
   package Gro is new Ricemath_Plates_Shells.Convergence (Real, Math, Growing);
   package Nan is new Ricemath_Plates_Shells.Convergence (Real, Math, Nan_At_3);
   package Inf is new Ricemath_Plates_Shells.Convergence (Real, Math, Infinite);
   package Ras is new Ricemath_Plates_Shells.Convergence (Real, Math, Raises);

   --  The tolerances of tests/convergence.rs (1e-11, 1e-7), widened for Float.
   Tight : constant Real := (if Real'Digits < 10 then 1.0E-4 else 1.0E-11);
   Leib  : constant Real := (if Real'Digits < 10 then 1.0E-3 else 1.0E-7);
   Rel   : constant Real := (if Real'Digits < 10 then 1.0E-5 else 1.0E-12);

   function Name_Is (E : Error; Want : String) return Boolean
   is (E.Kind = Invalid_Input and then E.Name (1 .. E.Name_Length) = Want);

   procedure Run_St is
   begin
      declare
         R : constant Geo.Sum_Result := Geo.Series_Sum_St (200, Rel);
      begin
         Assert (not R.Failed and then abs (R.Sum - 2.0) <= Tight
                 and then R.Terms < 60, "ST geometric");
      end;
      --  Given the documented tolerance, ST returns this binary-exact sum.
      declare
         R : constant Geo.Sum_Result := Geo.Series_Sum_St (200, 1.0E-4);
      begin
         Assert (not R.Failed and then R.Sum = 1.9998779296875
                 and then R.Terms = 14, "ST documented example");
      end;
      declare
         R : constant Bas.Sum_Result := Bas.Series_Sum_St (100_000, 1.0E-3);
      begin
         Assert (not R.Failed
                 and then abs (R.Sum - Basel_Sum) < 1.0 / Real (R.Terms),
                 "ST Basel tail bound");
      end;
      declare
         R : constant Lei.Sum_Result := Lei.Series_Sum_St (100_000, 1.0E-3);
      begin
         Assert (not R.Failed and then abs (R.Sum - Pi_Over_4)
                 <= 1.0 / (2.0 * Real (R.Terms) + 1.0) + Tight,
                 "ST Leibniz first omitted term");
      end;
      declare
         R : constant Har.Sum_Result := Har.Series_Sum_St (1000, 1.0E-3);
      begin
         Assert (not R.Failed and then R.Sum > 4.0 and then R.Terms < 1000,
                 "ST is not a divergence test");
      end;
   end Run_St;

   procedure Run_Aitken is
   begin
      declare
         R : constant Geo.Sum_Result := Geo.Series_Sum_Aitken (200, Rel);
      begin
         Assert (not R.Failed and then R.Terms = 4
                 and then abs (R.Sum - 2.0) <= Tight,
                 "A2 geometric exact after four terms");
      end;
      declare
         R : constant Lei.Sum_Result := Lei.Series_Sum_Aitken (10_000, 1.0E-9);
      begin
         Assert (not R.Failed and then abs (R.Sum - Pi_Over_4) <= Leib
                 and then R.Terms < 10_000, "A2 Leibniz");
      end;
   end Run_Aitken;

   procedure Run_Errors is
   begin
      --  Given invalid inputs, the error has the kind and name of Rust.
      declare
         A : constant Bas.Sum_Result := Bas.Series_Sum_St (10, 0.0);
         B : constant Bas.Sum_Result := Bas.Series_Sum_St (0, 1.0E-6);
         C : constant Bas.Sum_Result := Bas.Series_Sum_Aitken (2, 1.0E-6);
         D : constant Bas.Sum_Result := Bas.Series_Sum_Aitken (10, -1.0);
      begin
         Assert (A.Failed and then Message (A.Failure)
                 = "invalid input rel_tol: must be finite and greater than 0",
                 "ST rel_tol");
         Assert (B.Failed and then Message (B.Failure)
                 = "invalid input max_terms: must be at least 1",
                 "ST max_terms");
         Assert (C.Failed and then Message (C.Failure)
                 = "invalid input max_terms: Aitken needs at least 3 terms",
                 "A2 max_terms");
         Assert (D.Failed and then Name_Is (D.Failure, "rel_tol"),
                 "A2 rel_tol");
      end;
      declare
         A : constant Nan.Sum_Result := Nan.Series_Sum_St (10, 1.0E-6);
         B : constant Inf.Sum_Result := Inf.Series_Sum_Aitken (10, 1.0E-6);
         --  Keep every growing term and partial sum finite for each type.
         C : constant Gro.Sum_Result := Gro.Series_Sum_St
             ((if Real'Digits < 10 then 100 else 500), 1.0E-3);
         D : constant Har.Sum_Result := Har.Series_Sum_Aitken
             ((if Real'Digits < 10 then 3 else 1000), Rel);
      begin
         Assert (A.Failed and then Name_Is (A.Failure, "term"),
                 "non-finite term");
         Assert (B.Failed and then Name_Is (B.Failure, "term"),
                 "infinite term");
         Assert (C.Failed and then Name_Is (C.Failure, "max_terms"),
                 "ST no convergence");
         Assert (D.Failed and then Name_Is (D.Failure, "max_terms"),
                 "A2 no convergence");
      end;
   end Run_Errors;

   procedure Run_Callbacks is
   begin
      --  Given a term that raises, the exception reaches the caller.
      begin
         declare
            R : constant Ras.Sum_Result := Ras.Series_Sum_St (10, 1.0E-9);
         begin
            Assert (not R.Failed, "exception swallowed");
         end;
         Assert (False, "exception swallowed");
      exception
         when Program_Error => null;
      end;
      begin
         declare
            R : constant Ras.Sum_Result := Ras.Series_Sum_Aitken (10, 1.0E-9);
         begin
            Assert (not R.Failed, "A2 exception swallowed");
         end;
         Assert (False, "A2 exception swallowed");
      exception
         when Program_Error => null;
      end;
   end Run_Callbacks;

   procedure Run is
   begin
      Run_St;
      Run_Aitken;
      Run_Errors;
      Run_Callbacks;
   end Run;
end Convergence_Cases;
