with Ada.Unchecked_Conversion;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells.Circular_Offcentre;

package body Offcentre_Cases is
   function Cast is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   package Plates is new Generic_Plate (Real);
   package Math is new Ricemath_Plates_Shells.Generic_Float (Real);
   package Off is new Ricemath_Plates_Shells.Circular_Offcentre
     (Real, Plates, Math);
   package Replay is new Fixtures.Replays (Real);
   NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
   P   : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;

   procedure Run (Path : String; Max_Terms : Natural; Count : Natural) is
      Stats : Replay.Report;
      procedure Visit (R : Fixtures.Row) is
         function Arg (I : Positive) return Real is (Real (R.Args (I).Value));
         Terms   : constant Natural := Natural (R.Args (9).Value);
         Support : constant Edge :=
           (if R.Method = "ss" then Simply_Supported else Clamped);
         Plate   : constant Plates.Plate :=
           Plates.New_Plate (Arg (1), Arg (2), Arg (3)).Value;
         V       : Off.Offcentre_Result;
         Got     : Replay.Outcome;
      begin
         if R.Function_Name /= "circular_offcentre" or Terms > Max_Terms then
            return;
         end if;
         V := Off.Circular_Offcentre
           (Plate, Support, Arg (4), Arg (5), Arg (6), [Arg (7), Arg (8)],
            Terms);
         if V.Failed then
            Got.Failure := V.Failure;
         else
            Got.Length := 4;
            for I in 0 .. 3 loop
               Got.Data (I) := V.Value (I);
            end loop;
         end if;
         Replay.Compare (R, Got, Stats);
      end Visit;
   begin
      --  Given the reference data, when replayed, all values pass.
      Fixtures.Read (Path, Visit'Access);
      Assert (Stats.Failures = 0, "offcentre replay failures");
      Assert (Stats.Rows = Count, "offcentre replay rows");
   end Run;

   procedure Bad (Result : Off.Offcentre_Result; Name : String) is
   begin
      Assert (Result.Failed and then Result.Failure.Name_Length = Name'Length
        and then Result.Failure.Name (1 .. Name'Length) = Name,
        "error name " & Name);
   end Bad;

   procedure Errors is
      Point : constant Off.Point := [0.25, 1.0];
   begin
      --  Given an invalid input, when called, the error names it in Rust order.
      Bad (Off.Circular_Offcentre (P, Clamped, -1.0, 1.0, 0.5, Point, 20), "a");
      Bad (Off.Circular_Offcentre (P, Clamped, 1.0, NaN, 0.5, Point, 20), "p");
      Bad (Off.Circular_Offcentre (P, Clamped, 1.0, 1.0, 1.0, Point, 20), "c");
      Bad (Off.Circular_Offcentre (P, Clamped, 1.0, 1.0, 0.5, [1.5, 1.0], 20),
           "at");
      Bad (Off.Circular_Offcentre (P, Clamped, 1.0, 1.0, 0.5, [0.5, 0.0], 20),
           "at");
      Bad (Off.Circular_Offcentre (P, Clamped, 1.0, 1.0, 0.5, Point, 0),
           "terms");
   end Errors;
end Offcentre_Cases;
