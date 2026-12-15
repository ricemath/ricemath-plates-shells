with Ada.Command_Line;
with AUnit;                  use AUnit;
with Fixture_Tests;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Assertions;       use AUnit.Assertions;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;

procedure Test_Runner is

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   package Float_Plate is new Generic_Plate (Float);
   package Long_Float_Plate is new Generic_Plate (Long_Float);

   package Caller is new AUnit.Test_Caller (Fixture);
   package Fixture_Caller is new AUnit.Test_Caller (Fixture_Tests.Fixture);

   procedure Test_Version (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert
        (Version'Length = 5 and then Version (1 .. 5) = "0.1.1",
         "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Text (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert
        (Message (Invalid ("nu", "must be finite and in (-1, 0.5]"))
         = "invalid input nu: must be finite and in (-1, 0.5]",
         "InvalidInput text");
      Assert (Message ((Kind => Ok)) = "", "Ok has no text");
   end Test_Text;

   procedure Test_Plate_Float (F : in out Fixture) is
      pragma Unreferenced (F);
      use Float_Plate;
      R : constant Plate_Result := New_Plate (12.0, 1.0, 0.0);
      B : constant Plate_Result := New_Plate (0.0, 1.0, 0.3);
   begin
      Assert (not R.Failed and then R.Value.D = 1.0, "rigidity");
      Assert
        (B.Failed
         and then Message (B.Failure)
                  = "invalid input e: must be finite and greater than 0",
         "e check");
   end Test_Plate_Float;

   procedure Test_Plate_Long (F : in out Fixture) is
      pragma Unreferenced (F);
      use Long_Float_Plate;
      R : constant Plate_Result := New_Plate (12.0, 1.0, 0.0);
      B : constant Plate_Result := New_Plate (1.0, 1.0, -1.0);
   begin
      Assert (not R.Failed and then R.Value.D = 1.0, "rigidity");
      Assert
        (B.Failed
         and then Message (B.Failure)
                  = "invalid input nu: must be finite and in (-1, 0.5]",
         "nu check");
   end Test_Plate_Long;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version", Test_Version'Access));
      S.Add_Test (Caller.Create ("Error text", Test_Text'Access));
      S.Add_Test (Caller.Create ("Plate Float", Test_Plate_Float'Access));
      S.Add_Test (Caller.Create ("Plate Long_Float", Test_Plate_Long'Access));
      S.Add_Test
        (Fixture_Caller.Create
           ("Fixture rows", Fixture_Tests.Test_Reader'Access));
      S.Add_Test
        (Fixture_Caller.Create
           ("Fixture bad row", Fixture_Tests.Test_Bad_Row'Access));
      S.Add_Test
        (Fixture_Caller.Create
           ("Fixture replay", Fixture_Tests.Test_Replay'Access));
      S.Add_Test
        (Fixture_Caller.Create
           ("Replay bounds", Fixture_Tests.Test_Comparison'Access));
      S.Add_Test
        (Fixture_Caller.Create
           ("Reader edge cases", Fixture_Tests.Test_Reader_Edges'Access));
      return S;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
