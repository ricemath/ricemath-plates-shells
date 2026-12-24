with Test_Docs;
with Test_Uncertain;
with Test_Circular;
with Test_Annular;
with Test_Load;
with Dome_Levy_Cases;
with Membrane_Navier_Cases;
with Convergence_Cases;
with Ada.Exceptions;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.IO_Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO; use Ada.Text_IO;
with Fixtures;
with Ricemath_Plates_Shells.Generic_Float;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;

procedure Test_Runner with SPARK_Mode => Off is -- Test IO and float arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Float_Plate is new Generic_Plate (Float);
   package Long_Float_Plate is new Generic_Plate (Long_Float);
   package Caller is new AUnit.Test_Caller (Fixture);
   procedure Test_Version (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert (Version'Length = 5 and then Version (1 .. 5) = "0.1.2", "Version equals Cargo.toml");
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
      Assert (B.Failed and then Message (B.Failure)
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
      Assert (B.Failed and then Message (B.Failure)
              = "invalid input nu: must be finite and in (-1, 0.5]",
              "nu check");
   end Test_Plate_Long;
   use type Fixtures.Number_Kind;
   function Cast is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   --  Independent count with the Go reader's comment/header rules.
   function Go_Row_Count (Path : String) return Natural is
      File : File_Type;
      Count : Natural := 0;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         if Ada.Strings.Fixed.Index (Get_Line (File), "#") /= 1 then
            Count := Count + 1;
         end if;
      end loop;
      Close (File);
      return Count - 1;
   end Go_Row_Count;
   procedure Test_Reader is
      Count : Natural := 0;
      File : File_Type;
      Names : constant array (1 .. 2) of Unbounded_String :=
        [To_Unbounded_String ("cases.tsv"), To_Unbounded_String ("cases_f32.tsv")];
      procedure Visit (R : Fixtures.Row) is
      begin
         Assert (R.Line > 0, "physical line number");
         Count := Count + 1;
      end Visit;
   begin
      --  Given each fixture, reading it matches the independent Go count.
      for Name of Names loop
         Count := 0;
         Fixtures.Read ("tests/fixtures/" & To_String (Name), Visit'Access);
         Assert (Count > 0 and Count = Go_Row_Count
           ("go/testdata/fixtures/" & To_String (Name)), To_String (Name));
      end loop;
      Assert (Fixtures.Parse_Number ("nan").Kind = Fixtures.Not_A_Number
        and Fixtures.Parse_Number ("inf").Kind = Fixtures.Positive_Infinity
        and Fixtures.Parse_Number ("-inf").Kind = Fixtures.Negative_Infinity
        and Fixtures.Parse_Number ("-").Kind = Fixtures.Missing, "tokens");
      --  Given a malformed row, reading it reports its physical line.
      Create (File, Out_File, "target/ada/bad.tsv");
      Put_Line (File, "# comment" & Character'Val (13));
      Put_Line (File, Fixtures.Header & Character'Val (13));
      Put_Line (File, "too few fields");
      Close (File);
      begin
         Fixtures.Read ("target/ada/bad.tsv", Visit'Access);
         Assert (False, "bad row accepted");
      exception
         when E : Ada.IO_Exceptions.Data_Error =>
            Assert (Ada.Exceptions.Exception_Message (E) =
              "target/ada/bad.tsv line 3: invalid fixture row", "line");
      end;
   end Test_Reader;
   generic
      type Real is digits <>;
   procedure Check_Replay (Path : String);
   procedure Check_Replay (Path : String) is
      package Replay is new Fixtures.Replays (Real);
      package Plates is new Generic_Plate (Real);
      function Evaluate (R : Fixtures.Row) return Replay.Outcome is
         function Arg (I : Positive) return Real is
           (if R.Args (I).Kind = Fixtures.Finite then Real (R.Args (I).Value)
            else Real (Cast (16#7ff8_0000_0000_0000#)));
         P : constant Plates.Plate_Result :=
           Plates.New_Plate (Arg (1), Arg (2), Arg (3));
         Got : Replay.Outcome;
         S : Replay.Report;
         C : Fixtures.Row := R;
      begin
         if P.Failed then
            Got.Failure := P.Failure;
         else
            Got.Length := 1;
            Got.Data (0) := P.Value.D;
         end if;
         Replay.Compare (R, (others => <>), S);
         Assert (S.Failures > 0, "reject missing value/error");
         if not P.Failed then
            C.Oracle.Value := C.Oracle.Value + 2.0 * R.K.Value
              * Long_Float (Real'Model_Epsilon) * R.Scale.Value;
            C.X := C.Oracle;
            Replay.Compare (C, Got, S);
            Assert (S.Failures = 3, "reject results outside O and X bounds");
         end if;
         return Got;
      end Evaluate;
      S : constant Replay.Report :=
        Replay.Replay (Path, "plate", "-", Evaluate'Access);
   begin
      --  Given both precisions, replay accepts plates and rejects bad results.
      Assert (S.Rows = 13 and S.Error_Rows = 6 and S.Failures = 0,
              "actual plate replay");
   end Check_Replay;
   generic
      type Real is digits <>;
   procedure Check_Float;
   procedure Check_Float is
      package M is new Ricemath_Plates_Shells.Generic_Float (Real);
      Tiny : constant Real := Real'Model_Epsilon / 4.0;
      NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
      Inf : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
      procedure Near (Got, Want : Real) is
      begin
         Assert (abs (Got - Want) <= 16.0 * Real'Model_Epsilon * abs Want,
                 "float helper");
      end Near;
   begin
      --  Given the Go inputs and edge cases, helpers agree within 16 eps.
      Near (M.Absolute (-2.0), 2.0);
      Near (M.Sqrt (4.0), 2.0);
      Near (M.Ln (1.0), 0.0);
      Near (M.Ln_1p (0.0), 0.0);
      Near (M.Hypot (3.0, 4.0), 5.0);
      Near (M.Exp (0.0), 1.0);
      Near (M.Exp_M1 (0.0), 0.0);
      Near (M.Sin (0.0), 0.0);
      Near (M.Cos (0.0), 1.0);
      Near (M.Ln_Ratio (1.0, 1.0), 0.0);
      Near (M.Ln_Ratio (8.0, 1.0), M.Ln (8.0));
      Near (M.Ln_1p (Tiny), Tiny);
      Near (M.Exp_M1 (-Tiny), -Tiny);
      Near (M.Hypot (Real'Last / 4.0, Real'Last / 4.0),
            (Real'Last / 4.0) * M.Sqrt (2.0));
      Assert (M.Is_NaN (NaN) and not M.Is_NaN (Inf)
        and not M.Is_Finite (NaN) and not M.Is_Finite (Inf)
        and M.Is_Finite (1.0), "classification");
      Assert (M.Is_NaN (M.Minimum (2.0, NaN))
        and M.Is_NaN (M.Maximum (2.0, NaN))
        and M.Minimum (NaN, 2.0) = 2.0 and M.Maximum (NaN, 2.0) = 2.0
        and M.Minimum (1.0, 2.0) = 1.0
        and M.Maximum (2.0, 1.0) = 2.0, "min/max");
   end Check_Float;
   procedure Test_Fixtures (F : in out Fixture) is
      pragma Unreferenced (F);
      procedure Float_Math is new Check_Float (Float);
      procedure Long_Math is new Check_Float (Long_Float);
      procedure Single is new Check_Replay (Float);
      procedure Double is new Check_Replay (Long_Float);
   begin
      Float_Math;
      Long_Math;
      Test_Reader;
      Single ("tests/fixtures/cases_f32.tsv");
      Double ("tests/fixtures/cases.tsv");
   end Test_Fixtures;
   procedure Test_Circular_Plates (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Test_Circular;
   end Test_Circular_Plates;
   procedure Test_Annular_Plates (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Test_Annular;
   end Test_Annular_Plates;
   procedure Test_Load_Plates (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Test_Load;
   end Test_Load_Plates;
   procedure Test_Domes (F : in out Fixture) is
      pragma Unreferenced (F);
      package F64 is new Dome_Levy_Cases (Long_Float);
      package F32 is new Dome_Levy_Cases (Float);
   begin
      F64.Run ("tests/fixtures/cases.tsv");
      F32.Run ("tests/fixtures/cases_f32.tsv");
   end Test_Domes;
   procedure Test_Membrane (F : in out Fixture) is pragma Unreferenced (F);
      package F64 is new Membrane_Navier_Cases (Long_Float); package F32 is new Membrane_Navier_Cases (Float);
   begin F64.Run ("tests/fixtures/cases.tsv"); F32.Run ("tests/fixtures/cases_f32.tsv"); end Test_Membrane;
   procedure Test_Convergence (F : in out Fixture) is
      pragma Unreferenced (F);
      package F64 is new Convergence_Cases (Long_Float);
      package F32 is new Convergence_Cases (Float);
   begin
      F64.Run;
      F32.Run;
   end Test_Convergence;
   procedure Test_Docs_Example (F : in out Fixture) is pragma Unreferenced (F);
   begin Test_Docs.Check_Example; end Test_Docs_Example;
   procedure Test_Uncertain_Reference (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Test_Uncertain.Check_Reference;
   end Test_Uncertain_Reference;
   procedure Test_Uncertain_Behaviour (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Test_Uncertain.Check_Behaviour;
   end Test_Uncertain_Behaviour;
   procedure Test_Docs_Names (F : in out Fixture) is pragma Unreferenced (F);
   begin Test_Docs.Check_Names; end Test_Docs_Names;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version", Test_Version'Access));
      S.Add_Test (Caller.Create ("Error text", Test_Text'Access));
      S.Add_Test (Caller.Create ("Plate Float", Test_Plate_Float'Access));
      S.Add_Test (Caller.Create ("Plate Long_Float", Test_Plate_Long'Access));
      S.Add_Test (Caller.Create ("Fixtures and replay", Test_Fixtures'Access));
      S.Add_Test (Caller.Create ("Circular Float and Long_Float", Test_Circular_Plates'Access));
      S.Add_Test (Caller.Create ("Annular Float and Long_Float", Test_Annular_Plates'Access));
      S.Add_Test (Caller.Create ("Circular load and cylinder edge", Test_Load_Plates'Access));
      S.Add_Test (Caller.Create ("Dome and Levy", Test_Domes'Access));
      S.Add_Test (Caller.Create ("Membrane and Navier", Test_Membrane'Access));
      S.Add_Test (Caller.Create ("Series sums Float and Long_Float", Test_Convergence'Access));
      S.Add_Test (Caller.Create ("Uncertain reference rows", Test_Uncertain_Reference'Access));
      S.Add_Test (Caller.Create ("Uncertain behaviour", Test_Uncertain_Behaviour'Access));
      S.Add_Test (Caller.Create ("Docs example equals program", Test_Docs_Example'Access));
      S.Add_Test (Caller.Create ("Docs name every function", Test_Docs_Names'Access));
      return S;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   use type AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
