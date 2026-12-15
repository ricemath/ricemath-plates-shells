with Ricemath_Plates_Shells.Generic_Float;

package body Ricemath_Plates_Shells.Annular
  with SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   package Math is new Generic_Float (Real);
   One     : constant Real := Real (Long_Float'(1.0));
   Two     : constant Real := Real (Long_Float'(2.0));
   Three   : constant Real := Real (Long_Float'(3.0));
   Four    : constant Real := Real (Long_Float'(4.0));
   Sixteen : constant Real := Real (Long_Float'(16.0));
   Pi      : constant Real := Real (Long_Float'(3.141592653589793));

   type Geometry is record
      Nu, A, B, R, Rho, Rho2, Be2, Lg, Lb, Om, Omb, Den : Real;
   end record;

   function Check (A, B, Load : Real; Name : String; R : Real) return Error;
   function Finish (V : Annular_Values) return Annular_Result;
   function Inner_Values
     (Support : Edge; P, D : Real; G : Geometry) return Annular_Values;
   function Prepare (Nu, A, B, R : Real) return Geometry;
   function Uniform_Values
     (Support : Edge; Q, D : Real; G : Geometry) return Annular_Values;

   function Annular_Inner_Load
     (Plate : Plates.Plate; Support : Edge; A, B, P, R : Real)
      return Annular_Result
   is
      E : constant Error := Check (A, B, P, "p", R);
   begin
      if E.Kind = Invalid_Input then
         return (True, E);
      end if;
      return
        Finish
          (Inner_Values (Support, P, Plate.D, Prepare (Plate.Nu, A, B, R)));
   end Annular_Inner_Load;

   function Annular_Uniform
     (Plate : Plates.Plate; Support : Edge; A, B, Q, R : Real)
      return Annular_Result
   is
      E : constant Error := Check (A, B, Q, "q", R);
   begin
      if E.Kind = Invalid_Input then
         return (True, E);
      end if;
      return
        Finish
          (Uniform_Values (Support, Q, Plate.D, Prepare (Plate.Nu, A, B, R)));
   end Annular_Uniform;

   function Check (A, B, Load : Real; Name : String; R : Real) return Error is
   begin
      if not (A'Valid and then A > 0.0) then
         return Invalid ("a", "must be finite and greater than 0");
      end if;
      if not (B'Valid and then B > 0.0 and then B < A) then
         return Invalid ("b", "must be finite and in (0, a)");
      end if;
      if not Load'Valid then
         return Invalid (Name, "must be finite");
      end if;
      if not (R'Valid and then R >= B and then R <= A) then
         return Invalid ("r", "must be finite and in its stated range");
      end if;
      --  A zero ratio makes ln(B/A) nonfinite in the Rust evaluation.
      --  Check it before calling the Ada logarithm, which raises at zero.
      if B / A = 0.0 then
         return Invalid ("result", "the result is outside the finite range");
      end if;
      return (Kind => Ok);
   end Check;

   function Finish (V : Annular_Values) return Annular_Result is
   begin
      if not (for all Item of V => Item'Valid) then
         return
           (True,
            Invalid ("result", "the result is outside the finite range"));
      end if;
      return (False, V);
   end Finish;

   function Inner_Values
     (Support : Edge; P, D : Real; G : Geometry) return Annular_Values
   is
      Nu            : constant Real := G.Nu;
      C1, C2, M, KK : Real;
   begin
      case Support is
         when Clamped          =>
            C2 := ((One + Nu) * G.Lb + One) * G.Be2 / G.Den;
            C1 := -C2;

         when Simply_Supported =>
            C2 := (One + Nu) * G.Lb * G.Be2 / ((One - Nu) * G.Omb);
            C1 := (-One + (One - Nu) * C2) / (One + Nu);
      end case;
      M := P / (Four * Pi);
      KK := M * G.A / D;
      return
        [-(G.A * KK)
         * (-(G.Om / Four)
            - G.Rho2 * G.Lg / Two
            + C1 * G.Om / Two
            - C2 * G.Lg),
         KK * (G.Rho * G.Lg + C1 * G.Rho + C2 / G.Rho),
         -(M
           * ((One + Nu)
              * G.Lg
              + One
              + (One + Nu) * C1
              - (One - Nu) * C2 / G.Rho2)),
         -(M
           * ((One + Nu)
              * G.Lg
              + Nu
              + (One + Nu) * C1
              + (One - Nu) * C2 / G.Rho2)),
         -(P / (Two * Pi)) / G.R];
   end Inner_Values;

   function Prepare (Nu, A, B, R : Real) return Geometry is
      Rho  : constant Real := R / A;
      Be   : constant Real := B / A;
      Lg   : constant Real := Math.Ln_Ratio (R, A);
      Lb   : constant Real := Math.Ln_Ratio (B, A);
      Rho2 : constant Real := Rho * Rho;
      Be2  : constant Real := Be * Be;
      Om   : constant Real := (A - R) / A * ((A + R) / A);
      Omb  : constant Real := (A - B) / A * ((A + B) / A);
      Den  : constant Real := (One + Nu) * Be2 + (One - Nu);
   begin
      return (Nu, A, B, R, Rho, Rho2, Be2, Lg, Lb, Om, Omb, Den);
   end Prepare;

   function Uniform_Values
     (Support : Edge; Q, D : Real; G : Geometry) return Annular_Values
   is
      Nu                  : constant Real := G.Nu;
      C1, C2, Rhs1, KK, M : Real;
   begin
      case Support is
         when Clamped          =>
            Rhs1 := G.Be2 * (Four * (One + Nu) * G.Lb + (One - Nu));
            C2 := -((Rhs1 + (One + Nu)) * G.Be2) / G.Den;
            C1 := -One - C2;

         when Simply_Supported =>
            C2 :=
              -(G.Be2
                * ((Three + Nu) * G.Omb + Four * (One + Nu) * G.Be2 * G.Lb))
              / ((One - Nu) * G.Omb);
            C1 := (Four * G.Be2 - (Three + Nu) + (One - Nu) * C2) / (One + Nu);
      end case;
      KK := Q / D * G.A * G.A * G.A / Sixteen;
      M := Q * G.A * G.A / Sixteen;
      return
        [-(G.A * KK)
         * (G.Om
            * (One + G.Rho2)
            / Four
            + G.Be2 * G.Om
            + Two * G.Be2 * G.Rho2 * G.Lg
            + C1 * G.Om / Two
            - C2 * G.Lg),
         KK
         * (G.Rho
            * G.Rho2
            - Four * G.Be2 * G.Rho * G.Lg
            + C1 * G.Rho
            + C2 / G.Rho),
         -(M
           * ((Three + Nu)
              * G.Rho2
              - Four * G.Be2 * ((One + Nu) * G.Lg + One)
              + (One + Nu) * C1
              - (One - Nu) * C2 / G.Rho2)),
         -(M
           * ((One + Three * Nu)
              * G.Rho2
              - Four * G.Be2 * ((One + Nu) * G.Lg + Nu)
              + (One + Nu) * C1
              + (One - Nu) * C2 / G.Rho2)),
         -(Q * G.A / Two) * ((G.R - G.B) / G.A * ((G.R + G.B) / G.A) / G.Rho)];
   end Uniform_Values;
end Ricemath_Plates_Shells.Annular;
