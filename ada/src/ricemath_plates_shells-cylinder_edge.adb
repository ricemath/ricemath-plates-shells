package body Ricemath_Plates_Shells.Cylinder_Edge
  with SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   function Fail (Name, Reason : String) return Edge_Result
   is (True, Invalid (Name, Reason));

   function Cylinder_Edge
     (Plate : Plates.Plate; Radius, M0, Q0, X : Real) return Edge_Result
   is
      One               : constant Real := Real (Long_Float'(1.0));
      Two               : constant Real := Real (Long_Float'(2.0));
      Three             : constant Real := Real (Long_Float'(3.0));
      Nu                : constant Real := Plate.Nu;
      D                 : constant Real := Plate.D;
      Be, Bx, E, F1, F2 : Real;
      V                 : Edge_Values;
   begin
      if not (Radius'Valid and then Radius > 0.0) then
         return Fail ("radius", "must be finite and greater than 0");
      end if;
      if not M0'Valid then
         return Fail ("m0", "must be finite");
      end if;
      if not Q0'Valid then
         return Fail ("q0", "must be finite");
      end if;
      if not (X'Valid and then X >= 0.0 and then X <= Real'Last) then
         return Fail ("x", "must be finite and in its stated range");
      end if;
      Be :=
        Math.Sqrt (Math.Sqrt (Three * ((One - Nu) * (One + Nu))))
        / Math.Sqrt (Radius * Plate.H);
      Bx := Be * X;
      E := Math.Exp (-Bx);
      F1 := E * Math.Cos (Bx);
      F2 := E * Math.Sin (Bx);
      V (0) := (Be * M0 * (F2 - F1) - Q0 * F1) / (Two * Be * Be * Be * D);
      V (1) := (Two * Be * M0 * F1 + Q0 * (F1 + F2)) / (Two * Be * Be * D);
      V (2) := M0 * (F1 + F2) + Q0 / Be * F2;
      V (3) := Q0 * (F1 - F2) - Two * Be * M0 * F2;
      if not (for all Item of V => Item'Valid) then
         return Fail ("result", "the result is outside the finite range");
      end if;
      return (False, V);
   end Cylinder_Edge;
end Ricemath_Plates_Shells.Cylinder_Edge;
