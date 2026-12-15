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
   function Ellipsoid_Finish (P, A, B, Phi, R2 : Real) return Membrane_Result
   is (Finish
         ([P * R2 / 2.0,
           P
           * R2
           * (B * B - (A - B) * (A + B) * (Math.Sin (Phi)**2))
           / (2.0 * B * B)]));
   function Torus_Finish (P, A, R0, R : Real) return Membrane_Result
   is (Finish ([P * A * (R + R0) / (2.0 * R), P * A / 2.0]));
   function Cone_Pressure (P, Alpha, R0 : Real) return Membrane_Result
   is (if not P'Valid
       then Fail ("p", "must be finite")
       elsif not Alpha'Valid
       then Fail ("alpha", "must be finite")
       elsif Alpha < 0.0 or else Alpha >= Math.Pi * 0.5
       then Fail ("alpha", "must be in [0, pi / 2)")
       elsif Bad_Positive (R0)
       then Fail ("r0", Positive)
       else
         Finish
           ([P * R0 / Math.Cos (Alpha) / 2.0, P * R0 / Math.Cos (Alpha)]));
   function Cylinder_Pressure (P, Radius : Real) return Membrane_Result
   is (if not P'Valid
       then Fail ("p", "must be finite")
       elsif Bad_Positive (Radius)
       then Fail ("radius", Positive)
       else Finish ([P * Radius / 2.0, P * Radius]));
   function Ellipsoid_Pressure (P, A, B, Phi : Real) return Membrane_Result
   is (if not P'Valid
       then Fail ("p", "must be finite")
       elsif Bad_Positive (A)
       then Fail ("a", Positive)
       elsif Bad_Positive (B)
       then Fail ("b", Positive)
       elsif not (Phi'Valid and then Phi >= 0.0 and then Phi <= Math.Pi)
       then Fail ("phi", "must be finite and in its stated range")
       else
         Ellipsoid_Finish
           (P,
            A,
            B,
            Phi,
            A / Math.Hypot (A * Math.Sin (Phi), B * Math.Cos (Phi)) * A));
   function Sphere_Pressure (P, Radius : Real) return Membrane_Result
   is (if not P'Valid
       then Fail ("p", "must be finite")
       elsif Bad_Positive (Radius)
       then Fail ("radius", Positive)
       else Finish ([P * Radius / 2.0, P * Radius / 2.0]));
   function Torus_Pressure (P, A, R0, Phi : Real) return Membrane_Result
   is (if not P'Valid
       then Fail ("p", "must be finite")
       elsif Bad_Positive (A)
       then Fail ("a", Positive)
       elsif not R0'Valid
       then Fail ("r0", "must be finite")
       elsif R0 <= A
       then Fail ("r0", "must be greater than a")
       elsif not Phi'Valid
       then Fail ("phi", "must be finite")
       else Torus_Finish (P, A, R0, R0 + A * Math.Sin (Phi)));
end Ricemath_Plates_Shells.Membrane;
