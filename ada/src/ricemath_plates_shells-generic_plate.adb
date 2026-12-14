package body Ricemath_Plates_Shells.Generic_Plate
  with SPARK_Mode => Off  --  float arithmetic
is

   function Finite (V : Real) return Boolean
   is (V'Valid);

   function New_Plate (E, H, Nu : Real) return Plate_Result is
      Twelve : constant Real := 12.0;
      D      : Real;
   begin
      if not (Finite (E) and then E > 0.0) then
         return (True, Invalid ("e", "must be finite and greater than 0"));
      end if;
      if not (Finite (H) and then H > 0.0) then
         return (True, Invalid ("h", "must be finite and greater than 0"));
      end if;
      if not (Finite (Nu) and then Nu > -1.0 and then Nu <= 0.5) then
         return (True, Invalid ("nu", "must be finite and in (-1, 0.5]"));
      end if;
      D := E * H * H * H / (Twelve * ((1.0 - Nu) * (1.0 + Nu)));
      if not (Finite (D) and then D > 0.0) then
         return
           (True,
            Invalid ("h", "the rigidity is not finite and > 0 in the type"));
      end if;
      return (False, (E => E, H => H, Nu => Nu, D => D));
   end New_Plate;

end Ricemath_Plates_Shells.Generic_Plate;
