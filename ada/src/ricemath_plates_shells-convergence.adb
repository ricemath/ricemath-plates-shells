package body Ricemath_Plates_Shells.Convergence
  with SPARK_Mode => Off --  Series sums use floating point arithmetic.
is
   use type Interfaces.Unsigned_32;

   function Fail (Name, Reason : String) return Sum_Result
   is (True, Invalid (Name, Reason));

   function Bad_Tol (Rel_Tol : Real) return Boolean
   is (not (Math.Is_Finite (Rel_Tol) and then Rel_Tol > 0.0));

   Bad_Tol_Text : constant String := "must be finite and greater than 0";

   function Series_Sum_St
     (Max_Terms : Interfaces.Unsigned_32; Rel_Tol : Real) return Sum_Result
   is
      Sum : Real := 0.0;
      T   : Real;
   begin
      if Bad_Tol (Rel_Tol) then
         return Fail ("rel_tol", Bad_Tol_Text);
      elsif Max_Terms = 0 then
         return Fail ("max_terms", "must be at least 1");
      end if;
      for K in 0 .. Max_Terms - 1 loop
         T := Term (K);
         if not Math.Is_Finite (T) then
            return Fail ("term", "must be finite");
         end if;
         Sum := Sum + T;
         if not Math.Is_Finite (Sum) then
            return Fail ("sum", "must be finite");
         end if;
         if abs T <= Rel_Tol * abs Sum then
            return (False, Sum, K + 1);
         end if;
      end loop;
      return Fail ("max_terms", "no stop rule holds within max_terms terms");
   end Series_Sum_St;

   function Series_Sum_Aitken
     (Max_Terms : Interfaces.Unsigned_32; Rel_Tol : Real) return Sum_Result
   is
      Sum      : Real := 0.0;
      Prev1    : Real := 0.0;  --  p(n-1)
      Prev2    : Real := 0.0;  --  p(n-2)
      Last     : Real := 0.0;
      Has_Last : Boolean := False;
      T        : Real;
   begin
      if Bad_Tol (Rel_Tol) then
         return Fail ("rel_tol", Bad_Tol_Text);
      elsif Max_Terms < 3 then
         return Fail ("max_terms", "Aitken needs at least 3 terms");
      end if;
      for K in 0 .. Max_Terms - 1 loop
         T := Term (K);
         if not Math.Is_Finite (T) then
            return Fail ("term", "must be finite");
         end if;
         Sum := Sum + T;
         if not Math.Is_Finite (Sum) then
            return Fail ("sum", "must be finite");
         end if;
         if K >= 2 then
            declare
               D1  : constant Real := Sum - Prev1;
               Dd  : constant Real := Sum - 2.0 * Prev1 + Prev2;
               Est : constant Real :=
                 (if Dd = 0.0 then Sum else Sum - (D1 * D1) / Dd);
            begin
               if not Math.Is_Finite (Est) then
                  return Fail ("extrapolated sum", "must be finite");
               end if;
               if Has_Last and then abs (Est - Last) <= Rel_Tol * abs Est
               then
                  return (False, Est, K + 1);
               end if;
               Last := Est;
               Has_Last := True;
            end;
         end if;
         Prev2 := Prev1;
         Prev1 := Sum;
      end loop;
      return
        Fail
          ("max_terms", "extrapolated sums do not agree within max_terms terms");
   end Series_Sum_Aitken;
end Ricemath_Plates_Shells.Convergence;
