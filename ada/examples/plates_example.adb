with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells.Circular;
with Ricemath_Plates_Shells.Membrane;
with Ricemath_Plates_Shells.Navier;

package body Plates_Example is
   use Ricemath_Plates_Shells;

   package Math is new Generic_Float (Long_Float);
   package Plates is new Generic_Plate (Long_Float);
   package Round is new Circular (Long_Float, Plates);
   package Shell is new Membrane (Long_Float, Math);
   package Series is new Navier (Long_Float, Plates, Math);

   function Num (X : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, X, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Num;

   procedure Run (Put : not null access procedure (Text : String)) is
      Steel : constant Plates.Plate_Result := Plates.New_Plate (210.0E9, 0.02, 0.3);
      Bad   : constant Plates.Plate_Result := Plates.New_Plate (0.0, 0.02, 0.3);
   begin
      declare
         Disc : constant Round.Circular_Result :=
           Round.Circular_Uniform (Steel.Value, Simply_Supported, 1.5, 10_000.0, 0.0);
         Tank : constant Shell.Membrane_Result := Shell.Sphere_Pressure (200_000.0, 2.0);
         Slab : constant Series.Navier_Result :=
           Series.Navier_Uniform (Steel.Value, [2.0, 1.0], 5_000.0, [1.0, 0.5], 49);
      begin
         Put ("Disc deflection at the centre: " & Num (Disc.Value (0)));
         Put ("Sphere membrane force: " & Num (Tank.Value (0)) & " " & Num (Tank.Value (1)));
         Put ("Slab deflection at the centre: " & Num (Slab.Value (0)));
      end;
      if Bad.Failed then
         Put ("Error: " & Message (Bad.Failure));
      end if;
   end Run;
end Plates_Example;
