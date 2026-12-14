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

end Ricemath_Plates_Shells;
