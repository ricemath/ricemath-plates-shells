package body Ricemath_Plates_Shells.Circular_Load
  with SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   One       : constant Real := Real (Long_Float'(1.0));
   Two       : constant Real := Real (Long_Float'(2.0));
   Three     : constant Real := Real (Long_Float'(3.0));
   Four      : constant Real := Real (Long_Float'(4.0));
   Sixteen   : constant Real := Real (Long_Float'(16.0));
   Bad_Range : constant String := "must be finite and in its stated range";

   function Fail (Name, Reason : String) return Load_Result
   is (True, Invalid (Name, Reason));

   function Finish (V : Load_Values; Name : String) return Load_Result
   is (if (for all Item of V => Item'Valid)
       then (False, V)
       else Fail (Name, "the result is outside the finite range"));

   function Circular_Point
     (Plate : Plates.Plate; Support : Edge; A, P, R : Real)
      return Load_Result
   is
      Nu  : constant Real := Plate.Nu;
      Pi  : constant Real := Math.Pi;
      Rho : Real;
      Lg  : Real;
      Om  : Real;
      K   : Real;
      M4  : Real;
      Sk  : Real;
      V   : Load_Values;
   begin
      if not (A'Valid and then A > 0.0) then
         return Fail ("a", "must be finite and greater than 0");
      end if;
      if not P'Valid then
         return Fail ("p", "must be finite");
      end if;
      if not (R'Valid and then R > 0.0 and then R <= A) then
         return Fail ("r", Bad_Range);
      end if;
      Rho := R / A;
      Lg := Math.Ln_Ratio (R, A);
      Om := (A - R) / A * ((A + R) / A);
      K := P / (Sixteen * Pi) * (A * A) / Plate.D;
      M4 := P / (Four * Pi);
      Sk := P / (Four * Pi) * R / Plate.D;
      V (4) := -(P / (Two * Pi)) / R;
      case Support is
         when Clamped          =>
            V (0) := K * (Two * Rho * Rho * Lg + Om);
            V (1) := Sk * Lg;
            V (2) := -(M4 * (One + (One + Nu) * Lg));
            V (3) := -(M4 * (Nu + (One + Nu) * Lg));

         when Simply_Supported =>
            declare
               Cc : constant Real := (Three + Nu) / (One + Nu);
            begin
               V (0) := K * (Cc * Om + Two * Rho * Rho * Lg);
               V (1) := Sk * (Lg - One / (One + Nu));
               V (2) := -(M4 * (One + Nu) * Lg);
               V (3) := M4 * ((One - Nu) - (One + Nu) * Lg);
            end;
      end case;
      return Finish (V, "r");
   end Circular_Point;

   function Circular_Patch
     (Plate : Plates.Plate; Support : Edge; A, Q, C, R : Real)
      return Load_Result
   is
      Nu     : constant Real := Plate.Nu;
      G      : Real;
      Rho    : Real;
      Lg     : Real;
      G2     : Real;
      G4     : Real;
      Rho_Sq : Real;
      K1     : Real;
      Kk     : Real;
      M16    : Real;
      Omg    : Real;
      V      : Load_Values;
   begin
      if not (A'Valid and then A > 0.0) then
         return Fail ("a", "must be finite and greater than 0");
      end if;
      if not Q'Valid then
         return Fail ("q", "must be finite");
      end if;
      if not (C'Valid and then C > 0.0 and then C <= A) then
         return Fail ("c", Bad_Range);
      end if;
      if not (R'Valid and then R >= 0.0 and then R <= A) then
         return Fail ("r", Bad_Range);
      end if;
      G := C / A;
      Rho := R / A;
      Lg := Math.Ln_Ratio (C, A);
      G2 := G * G;
      G4 := G2 * G2;
      Rho_Sq := Rho * Rho;
      case Support is
         when Clamped          =>
            K1 := Four * G2 * Lg - G4;

         when Simply_Supported =>
            K1 :=
              ((One - Nu) * G4 + Four * G2 * ((One + Nu) * Lg - One))
              / (One + Nu);
      end case;
      Kk := Q / Plate.D * A * A * A / Sixteen;
      M16 := Q * A * A / Sixteen;
      Omg := (A - C) / A * ((A + C) / A);
      if R <= C then
         declare
            Wg : constant Real :=
              -(A * Kk) * (-((G4 + Two * G2) * Lg) + (K1 / Two - G2) * Omg);
            D2 : constant Real := (C - R) / A * ((C + R) / A);
         begin
            V (0) := Wg - A * Kk * (D2 * ((G2 + Rho_Sq) / Four + K1 / Two));
            V (1) := Kk * Rho * (Rho_Sq + K1);
            V (2) := -(M16 * ((Three + Nu) * Rho_Sq + (One + Nu) * K1));
            V (3) :=
              -(M16 * ((One + Three * Nu) * Rho_Sq + (One + Nu) * K1));
            V (4) := -(Q * R) / Two;
         end;
      else
         declare
            Lr  : constant Real := Math.Ln_Ratio (R, A);
            Lrg : constant Real := Math.Ln_Ratio (R, C);
            Om  : constant Real := (A - R) / A * ((A + R) / A);
         begin
            V (0) :=
              -(A * Kk)
              * (-(G4 * Lr) - Two * G2 * Lg - Two * G2 * Rho_Sq * Lrg
                 + (K1 / Two - G2) * Om);
            V (1) := Kk * (G4 / Rho + Four * G2 * Rho * Lrg + K1 * Rho);
            V (2) :=
              -(M16
                * (Four * G2 * ((One + Nu) * Lrg + One) + (One + Nu) * K1
                   - (One - Nu) * G4 / Rho_Sq));
            V (3) :=
              -(M16
                * (Four * G2 * ((One + Nu) * Lrg + Nu) + (One + Nu) * K1
                   + (One - Nu) * G4 / Rho_Sq));
            V (4) := -(Q * C * (C / R)) / Two;
         end;
      end if;
      return Finish (V, "q");
   end Circular_Patch;
end Ricemath_Plates_Shells.Circular_Load;
