--  The plate of the Rust crate, generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Plates_Shells.Generic_Plate with
    SPARK_Mode => Off  --  float arithmetic
is

   type Plate is record
      E  : Real := 1.0;
      H  : Real := 1.0;
      Nu : Real := 0.0;
      D  : Real := 1.0;
   end record;

   type Plate_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Plate;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Same checks, order and texts as Plate::new in src/plate.rs.
   function New_Plate (E, H, Nu : Real) return Plate_Result;

end Ricemath_Plates_Shells.Generic_Plate;
