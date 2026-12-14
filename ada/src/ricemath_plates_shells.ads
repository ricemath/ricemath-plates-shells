--  Plate and shell mechanics. Port of the Rust crate of the same name.
--  Errors are values, not exceptions.

package Ricemath_Plates_Shells
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   type Status_Kind is (Ok, Invalid_Input);

   Max_Text : constant := 64;

   subtype Text_Length is Natural range 0 .. Max_Text;

   --  An error value. Kind Ok means no error.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name_Length   : Text_Length := 0;
            Reason_Length : Text_Length := 0;
            Name          : String (1 .. Max_Text) := [others => ' '];
            Reason        : String (1 .. Max_Text) := [others => ' '];
      end case;
   end record;

   --  The support of a plate edge.
   type Edge is (Simply_Supported, Clamped);

   --  Makes the error of an argument that is not valid.
   function Invalid (Name : String; Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   --  The Rust Display text of an error. Empty for Ok.
   function Message (E : Error) return String;

   --  The plate of the Rust crate, generic over the float type.
   generic over the float type.

   generic
      type Real is digits <>;
   package Generic_Plate with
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

   end Generic_Plate;

end Ricemath_Plates_Shells;
