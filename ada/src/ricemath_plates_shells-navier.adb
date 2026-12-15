package body Ricemath_Plates_Shells.Navier
  with SPARK_Mode => Off --  Plate series use floating point arithmetic.
is
   use type Interfaces.Unsigned_32;
   type Kind is (Uniform_Load, Patch_Load, Point_Load);
   Range_Text : constant String := "must be finite and in its stated range";
   function Fail (Name, Reason : String) return Navier_Result
   is (True, Invalid (Name, Reason));
   function In_Range (X, Hi : Real) return Boolean
   is (X'Valid and then X >= 0.0 and then X <= Hi);
   function Bad_Positive (X : Real) return Boolean
   is (not (X'Valid and then X > 0.0));
   function Sn (K, X, A : Real) return Real
   is (Math.Sin (Math.Pi * (K * X / A)));
   function Inside (Size, Pos : Pair) return Boolean
   is (In_Range (Pos (0), Size (0)) and then In_Range (Pos (1), Size (1)));
   function Total
     (P        : Plates.Plate;
      Size     : Pair;
      At_Point : Pair;
      Terms    : Count;
      K        : Kind;
      C0       : Real;
      Pa       : Quad) return Navier_Result;
   --  Coefficient of the term (m, n); C0 is the constant factor.
   function Coefficient
     (K : Kind; C0, Mf, Nf : Real; Size : Pair; Pa : Quad) return Real
   is (case K is
         when Uniform_Load => C0 / (Mf * Nf),
         when Patch_Load   =>
           C0
           / (Mf * Nf)
           * Sn (Mf, Pa (0), Size (0))
           * Sn (Nf, Pa (1), Size (1))
           * Sn (Mf, Pa (2), 2.0 * Size (0))
           * Sn (Nf, Pa (3), 2.0 * Size (1)),
         when Point_Load   =>
           C0 * Sn (Mf, Pa (0), Size (0)) * Sn (Nf, Pa (1), Size (1)));
   function Navier_Patch
     (P        : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      Patch    : Quad;
      At_Point : Pair;
      Terms    : Count) return Navier_Result is
   begin
      if Bad_Positive (Size (0)) or else Bad_Positive (Size (1)) then
         return Fail ("size", "must be finite and greater than 0");
      end if;
      if not Q'Valid then
         return Fail ("q", "must be finite");
      end if;
      if Bad_Positive (Patch (2)) or else Bad_Positive (Patch (3)) then
         return Fail ("patch", "must be finite and greater than 0");
      end if;
      for D in 0 .. 1 loop
         if not In_Range (Patch (D) - Patch (D + 2) / 2.0, Size (D))
           or else not In_Range (Patch (D) + Patch (D + 2) / 2.0, Size (D))
         then
            return Fail ("patch", Range_Text);
         end if;
      end loop;
      return
        Total
          (P,
           Size,
           At_Point,
           Terms,
           Patch_Load,
           16.0 * Q / (Math.Pi * Math.Pi),
           Patch);
   end Navier_Patch;
   function Navier_Point
     (P        : Plates.Plate;
      Size     : Pair;
      Pf       : Real;
      Load     : Pair;
      At_Point : Pair;
      Terms    : Count) return Navier_Result is
   begin
      if Bad_Positive (Size (0)) or else Bad_Positive (Size (1)) then
         return Fail ("size", "must be finite and greater than 0");
      end if;
      if not Pf'Valid then
         return Fail ("p", "must be finite");
      end if;
      if not Inside (Size, Load) then
         return Fail ("load", Range_Text);
      end if;
      return
        Total
          (P,
           Size,
           At_Point,
           Terms,
           Point_Load,
           4.0 * Pf / Size (0) / Size (1),
           [Load (0), Load (1), 0.0, 0.0]);
   end Navier_Point;
   function Navier_Uniform
     (P : Plates.Plate; Size : Pair; Q : Real; At_Point : Pair; Terms : Count)
      return Navier_Result is
   begin
      if Bad_Positive (Size (0)) or else Bad_Positive (Size (1)) then
         return Fail ("size", "must be finite and greater than 0");
      end if;
      if not Q'Valid then
         return Fail ("q", "must be finite");
      end if;
      return
        Total
          (P,
           Size,
           At_Point,
           Terms,
           Uniform_Load,
           16.0 * Q / (Math.Pi * Math.Pi),
           [others => 0.0]);
   end Navier_Uniform;
   function Total
     (P        : Plates.Plate;
      Size     : Pair;
      At_Point : Pair;
      Terms    : Count;
      K        : Kind;
      C0       : Real;
      Pa       : Quad) return Navier_Result
   is
      A    : constant Real := Size (0);
      B    : constant Real := Size (1);
      X    : constant Real := At_Point (0);
      Y    : constant Real := At_Point (1);
      Pi2  : constant Real := Math.Pi * Math.Pi;
      Step : constant Count := (if K = Point_Load then 1 else 2);
      Nu   : constant Real := P.Nu;
      W    : Real := 0.0;
      Mx   : Real := 0.0;
      My   : Real := 0.0;
      Mxy  : Real := 0.0;
      Mf   : Real;
      Nf   : Real;
      Am   : Real;
      Bn   : Real;
      S2   : Real;
      G    : Real;
      Sxy  : Real;
      Cxy  : Real;
   begin
      if not Inside (Size, At_Point) then
         return Fail ("at", Range_Text);
      end if;
      if Terms = 0 then
         return Fail ("terms", "must be greater than 0");
      end if;
      for I in 0 .. (Terms - 1) / Step loop
         Mf := Real (1 + I * Step);
         for J in 0 .. (Terms - 1) / Step loop
            Nf := Real (1 + J * Step);
            Am := Mf / A;
            Bn := Nf / B;
            S2 := Am * Am + Bn * Bn;
            G := Coefficient (K, C0, Mf, Nf, Size, Pa) / (Pi2 * (S2 * S2));
            Sxy := Sn (Mf, X, A) * Sn (Nf, Y, B);
            Cxy :=
              Math.Cos (Math.Pi * (Mf * X / A))
              * Math.Cos (Math.Pi * (Nf * Y / B));
            W := W + G / Pi2 / P.D * Sxy;
            Mx := Mx + G * (Am * Am + Nu * (Bn * Bn)) * Sxy;
            My := My + G * (Bn * Bn + Nu * (Am * Am)) * Sxy;
            Mxy := Mxy + (-(G * (1.0 - Nu) * (Am * Bn) * Cxy));
         end loop;
      end loop;
      if (for all V of Quad'[W, Mx, My, Mxy] => V'Valid) then
         return (False, [W, Mx, My, Mxy]);
      end if;
      return Fail ("result", "the result is outside the finite range");
   end Total;
end Ricemath_Plates_Shells.Navier;
