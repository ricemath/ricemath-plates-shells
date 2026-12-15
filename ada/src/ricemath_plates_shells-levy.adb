package body Ricemath_Plates_Shells.Levy
  with SPARK_Mode => Off --  Plate series use floating point arithmetic.
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_32;
   function Fail (Name, Reason : String) return Levy_Result
   is (True, Invalid (Name, Reason));
   function Shape (T, S : Real; Support : Edge) return Levy_Values;
   function Solve
     (Plate    : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Interfaces.Unsigned_32;
      Support  : Edge) return Levy_Result;
   function Shape (T, S : Real; Support : Edge) return Levy_Values is
      E                   : constant Real := Math.Exp (-(T - S));
      Fs                  : constant Real := Math.Exp (-(2.0 * S));
      Gt                  : constant Real := Math.Exp (-(2.0 * T));
      Ems                 : constant Real := Math.Exp_M1 (-(2.0 * S));
      Emt                 : constant Real := Math.Exp_M1 (-(2.0 * T));
      Ch                  : constant Real := E * (1.0 + Fs) / (1.0 + Gt);
      Sh                  : constant Real := -(E * Ems) / (1.0 + Gt);
      Th, Hh, Den, Cs, Ss : Real;
   begin
      if Support = Simply_Supported then
         Th := -Emt / (1.0 + Gt);
         Hh := (2.0 + T * Th) / 2.0;
         return
           [1.0 - Hh * Ch + S / 2.0 * Sh,
            -(Hh * Sh) + (Sh + S * Ch) / 2.0,
            S / 2.0 * Sh - T * Th / 2.0 * Ch];
      end if;
      Den := 1.0 - 4.0 * T * Gt / Math.Exp_M1 (-(4.0 * T));
      Cs := -(E * (1.0 + Fs)) / Emt;
      Ss := E * Ems / Emt;
      return
        [1.0 - (Ch + T * Cs - S * Sh) / Den,
         (S * Ch - T * Ss) / Den,
         (Ch - T * Cs + S * Sh) / Den];
   end Shape;
   function Solve
     (Plate    : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Interfaces.Unsigned_32;
      Support  : Edge) return Levy_Result
   is
      A                                : constant Real := Size (0);
      B                                : constant Real := Size (1);
      X                                : constant Real := At_Point (0);
      Y                                : constant Real := At_Point (1);
      Sg                               : Real;
      M                                : Interfaces.Unsigned_64 := 1;
      Mf, Lam, T, S, Qm2, Wfac, Sx, Cx : Real;
      V                                : Four_Values := [others => 0.0];
      H                                : Levy_Values (0 .. 2);
   begin
      for Item of Size loop
         if not (Item'Valid and then Item > 0.0) then
            return Fail ("size", "must be finite and greater than 0");
         end if;
      end loop;
      if not Q'Valid then
         return Fail ("q", "must be finite");
      end if;
      if not (X'Valid and then X >= 0.0 and then X <= A) then
         return Fail ("at", "must be finite and in its stated range");
      end if;
      if not (Y'Valid and then Y >= -(B / 2.0) and then Y <= B / 2.0) then
         return Fail ("at", "must be finite and in its stated range");
      end if;
      if Terms = Interfaces.Unsigned_32'(0) then
         return Fail ("terms", "must be at least 1");
      end if;
      Sg := (if Y >= 0.0 then 1.0 else -1.0);
      while M <= Interfaces.Unsigned_64 (Terms) loop
         Mf := Real (M);
         Lam := Math.Pi * Mf / A;
         T := Lam * B * 0.5;
         S := Lam * abs Y;
         Qm2 := 4.0 * Q / (Mf * Math.Pi) / (Lam * Lam);
         Wfac := Qm2 / (Plate.D * (Lam * Lam));
         H := Shape (T, S, Support);
         Sx := Math.Sin (Lam * X);
         Cx := Math.Cos (Lam * X);
         V (0) := V (0) + Wfac * H (0) * Sx;
         V (1) := V (1) + Qm2 * (H (0) - Plate.Nu * H (2)) * Sx;
         V (2) := V (2) + Qm2 * (Plate.Nu * H (0) - H (2)) * Sx;
         V (3) := V (3) + (-((1.0 - Plate.Nu) * Qm2 * Sg * H (1) * Cx));
         M := M + 2;
      end loop;
      if not (for all Item of V => Item'Valid) then
         return Fail ("result", "the result is outside the finite range");
      end if;
      return (False, V);
   end Solve;
   function Levy_Simply_Supported
     (Plate    : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Interfaces.Unsigned_32) return Levy_Result
   is (Solve (Plate, Size, Q, At_Point, Terms, Simply_Supported));
   function Levy_Clamped
     (Plate    : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Interfaces.Unsigned_32) return Levy_Result
   is (Solve (Plate, Size, Q, At_Point, Terms, Clamped));
end Ricemath_Plates_Shells.Levy;
