package body Ricemath_Plates_Shells.Circular
  with SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   function Circular_Uniform
     (Plate : Plates.Plate; Support : Edge; A, Q, R : Real)
      return Circular_Result
   is
      One        : constant Real := Real (Long_Float'(1.0));
      Two        : constant Real := Real (Long_Float'(2.0));
      Three      : constant Real := Real (Long_Float'(3.0));
      Four       : constant Real := Real (Long_Float'(4.0));
      Sixteen    : constant Real := Real (Long_Float'(16.0));
      Sixty_Four : constant Real := Real (Long_Float'(64.0));
      Nu         : constant Real := Plate.Nu;
      S, QD      : Real;
      V          : Circular_Values;
   begin
      if not (A'Valid and then A > 0.0) then
         return (True, Invalid ("a", "must be finite and greater than 0"));
      end if;
      if not Q'Valid then
         return (True, Invalid ("q", "must be finite"));
      end if;
      if not (R'Valid and then R >= 0.0 and then R <= A) then
         return
           (True, Invalid ("r", "must be finite and in its stated range"));
      end if;
      S := (A - R) * (A + R);
      QD := Q / Plate.D;
      case Support is
         when Clamped          =>
            V :=
              [QD * S / Sixty_Four * S,
               -(QD * R / Sixteen * S),
               Q * ((Three + Nu) * S - Two * A * A) / Sixteen,
               Q * ((One + Three * Nu) * S - Two * Nu * A * A) / Sixteen,
               -(Q * R / Two)];

         when Simply_Supported =>
            V :=
              [QD * S / Sixty_Four * (Four * A * A / (One + Nu) + S),
               -(QD * R / Sixteen * (Two * A * A / (One + Nu) + S)),
               Q * ((Three + Nu) * S) / Sixteen,
               Q
               * (Two * (One - Nu) * A * A + (One + Three * Nu) * S)
               / Sixteen,
               -(Q * R / Two)];
      end case;
      if not (for all Item of V => Item'Valid) then
         return
           (True, Invalid ("a", "the result is outside the finite range"));
      end if;
      return (False, V);
   end Circular_Uniform;
end Ricemath_Plates_Shells.Circular;
