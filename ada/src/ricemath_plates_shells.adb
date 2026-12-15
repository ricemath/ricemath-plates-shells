package body Ricemath_Plates_Shells
  with SPARK_Mode => On
is

   function Invalid (Name : String; Reason : String) return Error is
      Result : Error (Invalid_Input);
   begin
      Result.Name_Length := Name'Length;
      Result.Reason_Length := Reason'Length;
      Result.Name (1 .. Name'Length) := Name;
      Result.Reason (1 .. Reason'Length) := Reason;
      return Result;
   end Invalid;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Ok            =>
            return "";

         when Invalid_Input =>
            return
              "invalid input "
              & E.Name (1 .. E.Name_Length)
              & ": "
              & E.Reason (1 .. E.Reason_Length);
      end case;
   end Message;

   package body Generic_Plate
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
               Invalid
                 ("h", "the rigidity is not finite and > 0 in the type"));
         end if;
         return (False, (E => E, H => H, Nu => Nu, D => D));
      end New_Plate;

   end Generic_Plate;

end Ricemath_Plates_Shells;
