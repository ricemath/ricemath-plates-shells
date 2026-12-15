package body Ricemath_Plates_Shells.Dome
  with SPARK_Mode => Off --  Membrane formulas use floating point arithmetic.
is
   function Fail (Name, Reason : String) return Dome_Result
   is (True, Invalid (Name, Reason));
   function Finish (V : Dome_Values) return Dome_Result
   is (if (for all X of V => X'Valid)
       then (False, V)
       else Fail ("result", "the result is outside the finite range"));
   function Sphere_Check
     (Load, Radius, Phi, Limit : Real; Name : String) return Error;
   function Conical_Roof_Weight (G, Alpha, S : Real) return Dome_Result is
      C, Sa : Real;
   begin
      if not G'Valid then
         return Fail ("g", "must be finite");
      end if;
      if not (Alpha'Valid
              and then Alpha >= 0.0
              and then Alpha <= Math.Pi * 0.5)
      then
         return Fail ("alpha", "must be finite and in its stated range");
      end if;
      if Alpha >= Math.Pi * 0.5 then
         return Fail ("alpha", "must be less than pi / 2");
      end if;
      if not (S'Valid and then S >= 0.0 and then S <= Real'Last) then
         return Fail ("s", "must be finite and in its stated range");
      end if;
      C := Math.Cos (Alpha);
      Sa := Math.Sin (Alpha);
      return Finish ([-(G * S / C / 2.0), -(G * S * (Sa * Sa) / C)]);
   end Conical_Roof_Weight;
   function Sphere_Check
     (Load, Radius, Phi, Limit : Real; Name : String) return Error is
   begin
      if not Load'Valid then
         return Invalid (Name, "must be finite");
      end if;
      if not (Radius'Valid and then Radius > 0.0) then
         return Invalid ("radius", "must be finite and greater than 0");
      end if;
      if not (Phi'Valid and then Phi >= 0.0 and then Phi <= Limit) then
         return Invalid ("phi", "must be finite and in its stated range");
      end if;
      return (Kind => Ok);
   end Sphere_Check;
   function Spherical_Dome_Snow (S, Radius, Phi : Real) return Dome_Result is
      E : constant Error := Sphere_Check (S, Radius, Phi, Math.Pi * 0.5, "s");
   begin
      if E.Kind /= Ok then
         return (True, E);
      end if;
      return
        Finish
          ([-(S * Radius) / 2.0, -(S * Radius / 2.0 * Math.Cos (2.0 * Phi))]);
   end Spherical_Dome_Snow;
   function Spherical_Dome_Weight (G, Radius, Phi : Real) return Dome_Result is
      E     : constant Error := Sphere_Check (G, Radius, Phi, Math.Pi, "g");
      Hc, C : Real;
   begin
      if E.Kind /= Ok then
         return (True, E);
      end if;
      if Phi >= Math.Pi then
         return Fail ("phi", "must be less than pi");
      end if;
      Hc := Math.Cos (Phi * 0.5);
      C := 2.0 * (Hc * Hc);
      return
        Finish ([-(G * Radius) / C, G * Radius * (1.0 / C - Math.Cos (Phi))]);
   end Spherical_Dome_Weight;
end Ricemath_Plates_Shells.Dome;
