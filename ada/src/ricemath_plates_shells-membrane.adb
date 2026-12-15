package body Ricemath_Plates_Shells.Membrane
  with SPARK_Mode => Off --  Membrane formulas use floating point arithmetic.
is
   function Fail (Name, Reason : String) return Membrane_Result
   is (True, Invalid (Name, Reason));
   function Finish (V : Membrane_Values) return Membrane_Result
   is (if (for all X of V => X'Valid)
       then (False, V)
       else Fail ("result", "the result is outside the finite range"));
   function Bad_Positive (X : Real) return Boolean
   is (not (X'Valid and then X > 0.0));
   Positive : constant String := "must be finite and greater than 0";
   function Sphere_Pressure (P, Radius : Real) return Membrane_Result is
      N : Real;
   begin
      if not P'Valid then
         return Fail ("p", "must be finite");
      end if;
      if Bad_Positive (Radius) then
         return Fail ("radius", Positive);
      end if;
      N := P * Radius / 2.0;
      return Finish ([N, N]);
   end Sphere_Pressure;
   function Cylinder_Pressure (P, Radius : Real) return Membrane_Result is
   begin
      if not P'Valid then
         return Fail ("p", "must be finite");
      end if;
      if Bad_Positive (Radius) then
         return Fail ("radius", Positive);
      end if;
      return Finish ([P * Radius / 2.0, P * Radius]);
   end Cylinder_Pressure;
   function Cone_Pressure (P, Alpha, R0 : Real) return Membrane_Result is
      C : Real;
   begin
      if not P'Valid then
         return Fail ("p", "must be finite");
      end if;
      if not Alpha'Valid then
         return Fail ("alpha", "must be finite");
      end if;
      if Alpha < 0.0 or else Alpha >= Math.Pi * 0.5 then
         return Fail ("alpha", "must be in [0, pi / 2)");
      end if;
      if Bad_Positive (R0) then
         return Fail ("r0", Positive);
      end if;
      C := Math.Cos (Alpha);
      return Finish ([P * R0 / C / 2.0, P * R0 / C]);
   end Cone_Pressure;
   function Ellipsoid_Pressure (P, A, B, Phi : Real) return Membrane_Result is
      S, Gg, R2 : Real;
   begin
      if not P'Valid then
         return Fail ("p", "must be finite");
      end if;
      if Bad_Positive (A) then
         return Fail ("a", Positive);
      end if;
      if Bad_Positive (B) then
         return Fail ("b", Positive);
      end if;
      if not (Phi'Valid and then Phi >= 0.0 and then Phi <= Math.Pi) then
         return Fail ("phi", "must be finite and in its stated range");
      end if;
      S := Math.Sin (Phi);
      Gg := Math.Hypot (A * S, B * Math.Cos (Phi));
      R2 := A / Gg * A;
      return
        Finish
          ([P * R2 / 2.0,
            P * R2 * (B * B - (A - B) * (A + B) * (S * S)) / (2.0 * B * B)]);
   end Ellipsoid_Pressure;
   function Torus_Pressure (P, A, R0, Phi : Real) return Membrane_Result is
      R : Real;
   begin
      if not P'Valid then
         return Fail ("p", "must be finite");
      end if;
      if Bad_Positive (A) then
         return Fail ("a", Positive);
      end if;
      if not R0'Valid then
         return Fail ("r0", "must be finite");
      end if;
      if R0 <= A then
         return Fail ("r0", "must be greater than a");
      end if;
      if not Phi'Valid then
         return Fail ("phi", "must be finite");
      end if;
      R := R0 + A * Math.Sin (Phi);
      return Finish ([P * A * (R + R0) / (2.0 * R), P * A / 2.0]);
   end Torus_Pressure;
end Ricemath_Plates_Shells.Membrane;
