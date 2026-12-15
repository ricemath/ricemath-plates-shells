with Ada.Exceptions;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.IO_Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO; use Ada.Text_IO;
with Ada.Strings.Unbounded.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;

package body Fixture_Tests with SPARK_Mode => Off is -- Test float arithmetic.
   use type Fixtures.Number_Kind;
   --  Independent count with the Go reader's comment/header rules.
   function Go_Row_Count (Path : String) return Natural is
      File : File_Type;
      Count : Natural := 0;
      Text : Unbounded_String;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         Ada.Strings.Unbounded.Text_IO.Get_Line (File, Text);
         if Length (Text) = 0 or else Element (Text, 1) /= '#' then
            Count := Count + 1;
         end if;
      end loop;
      Close (File);
      return Count - 1;
   end Go_Row_Count;

   procedure Test_Reader is
      Count : Natural := 0;
      procedure Visit (R : Fixtures.Row) is
      begin
         Assert (R.Line > 0, "physical line number");
         Count := Count + 1;
      end Visit;
   begin
      --  Given each fixture, reading it matches the independent Go count.
      for Single in Boolean loop
         declare
            Name : constant String :=
              (if Single then "cases_f32.tsv" else "cases.tsv");
         begin
            Count := 0;
            Fixtures.Read ("tests/fixtures/" & Name, Visit'Access);
            Assert (Count > 0 and Count =
              Go_Row_Count ("go/testdata/fixtures/" & Name), Name);
         end;
      end loop;
      Assert (Fixtures.Parse_Number ("nan").Kind = Fixtures.Not_A_Number
        and Fixtures.Parse_Number ("inf").Kind = Fixtures.Positive_Infinity
        and Fixtures.Parse_Number ("-inf").Kind = Fixtures.Negative_Infinity
        and Fixtures.Parse_Number ("-").Kind = Fixtures.Missing, "tokens");
   end Test_Reader;

   generic
      type Real is digits <>;
   procedure Check_Replay (Path : String);
   procedure Check_Replay (Path : String) is
      package Replay is new Fixtures.Replays (Real);
      type Mode is (Exact, Inside, Outside, Short, Wrong_Error);
      Current : Mode := Exact;
      function Evaluate (R : Fixtures.Row) return Replay.Outcome is
         Got : Replay.Outcome;
         S : Replay.Report;
         C : Fixtures.Row := R;
         Bound : constant Long_Float :=
           R.K.Value * Long_Float (Real'Model_Epsilon) * R.Scale.Value;
      begin
         if R.Error_Name /= "-" then
            Got.Failure := Invalid
              ((if Current = Wrong_Error then "wrong" else
                Slice (R.Error_Name, 14, Length (R.Error_Name))), "test");
         else
            Got.Length := (if Current = Short then 0 else R.Index + 1);
            Got.Data (R.Index) := Real (R.Oracle.Value +
              (case Current is when Inside => Bound / 2.0,
               when Outside => Bound * 2.0, when others => 0.0));
            --  Exercise X with the same bound, including rejected values.
            C.X := R.Oracle;
         end if;
         Replay.Compare (C, Got, S);
         Assert (S.Failures =
           (if R.Error_Name /= "-" then
              (if Current = Wrong_Error then 1 else 0)
            elsif Current = Outside then 2
            elsif Current = Short then 1 else 0), "comparison bounds/errors");
         return Got;
      end Evaluate;
   begin
      --  Given each precision, replay enforces bounds, lengths and errors.
      for M in Mode loop
         Current := M;
         declare
            Stats : constant Replay.Report :=
              Replay.Replay (Path, "plate", "-", Evaluate'Access);
         begin
            Assert (Stats.Rows = 13 and Stats.Error_Rows = 6, "replay counts");
            Assert ((Stats.Failures = 0) = (M in Exact | Inside),
                    "replay failures");
         end;
      end loop;
   end Check_Replay;

   procedure Test_Reader_Edges is
      Input, Output : File_Type;
      Seen : Boolean := False;
      procedure Visit (R : Fixtures.Row) is
      begin
         Assert (R.Args.Is_Empty and R.Line = 3, "empty args and CRLF");
         Seen := True;
      end Visit;
   begin
      Open (Input, In_File, "tests/fixtures/cases.tsv");
      Create (Output, Out_File, "target/ada/edges.tsv");
      Put_Line (Output, "# comment" & Character'Val (13));
      Put_Line (Output, Fixtures.Header & Character'Val (13));
      while not End_Of_File (Input) loop
         declare
            Line : constant String := Get_Line (Input);
            Start, Stop : Natural := Line'First;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Line /= Fixtures.Header
            then
               for I in 1 .. 3 loop
                  Start := Ada.Strings.Fixed.Index
                    (Line, "" & Fixtures.Tab, Start) + 1;
               end loop;
               Stop := Ada.Strings.Fixed.Index (Line, "" & Fixtures.Tab, Start);
               Put_Line (Output, Line (Line'First .. Start - 1)
                 & Line (Stop .. Line'Last) & Character'Val (13));
               exit;
            end if;
         end;
      end loop;
      Close (Input);
      Close (Output);
      Fixtures.Read ("target/ada/edges.tsv", Visit'Access);
      Assert (Seen, "empty arguments row visited");
      --  A malformed row must name its physical line.
      Create (Output, Out_File, "target/ada/bad.tsv");
      Put_Line (Output, "# comment");
      Put_Line (Output, Fixtures.Header);
      Put_Line (Output, "too few fields");
      Close (Output);
      begin
         Fixtures.Read ("target/ada/bad.tsv", Visit'Access);
         Assert (False, "bad row accepted");
      exception
         when E : Ada.IO_Exceptions.Data_Error =>
            Assert (Ada.Exceptions.Exception_Message (E) =
              "target/ada/bad.tsv line 3: invalid fixture row", "line");
      end;
   end Test_Reader_Edges;

   generic
      type Real is digits <>;
   procedure Check_Float;
   procedure Check_Float is
      package Math is new Ricemath_Plates_Shells.Generic_Float (Real);
      Tiny : constant Real := Real'Model_Epsilon / 4.0;
      function Cast is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
      NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
      Inf : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
      procedure Near (Got, Want : Real; Name : String) is
      begin
         Assert (abs (Got - Want) <= 16.0 * Real'Model_Epsilon
           * abs Want, Name);
      end Near;
   begin
      --  Given the Go helper inputs, both precisions give the same values.
      Assert (Math.Is_NaN (NaN) and not Math.Is_NaN (Inf)
        and not Math.Is_Finite (NaN) and not Math.Is_Finite (Inf)
        and Math.Is_Finite (1.0), "classification");
      Assert (Math.Is_NaN (Math.Minimum (2.0, NaN))
        and Math.Is_NaN (Math.Maximum (2.0, NaN))
        and Math.Minimum (NaN, 2.0) = 2.0
        and Math.Maximum (NaN, 2.0) = 2.0, "NaN min/max");
      Near (Math.Absolute (-2.0), 2.0, "absolute");
      Near (Math.Sqrt (4.0), 2.0, "sqrt");
      Near (Math.Ln (1.0), 0.0, "ln");
      Near (Math.Ln_1p (0.0), 0.0, "ln1p zero");
      Near (Math.Hypot (3.0, 4.0), 5.0, "hypot");
      Near (Math.Exp (0.0), 1.0, "exp");
      Near (Math.Exp_M1 (0.0), 0.0, "expm1 zero");
      Near (Math.Sin (0.0), 0.0, "sin");
      Near (Math.Cos (0.0), 1.0, "cos");
      Near (Math.Ln_Ratio (1.0, 1.0), 0.0, "equal ratio");
      Near (Math.Ln_Ratio (8.0, 1.0), Math.Ln (8.0), "far ratio");
      Near (Math.Exp (Math.Ln (2.0)), 2.0, "exp/log nonzero");
      Near (Math.Ln_1p (0.5), Math.Ln (1.5), "ln1p nonzero");
      Near (Math.Exp_M1 (0.5), Math.Exp (0.5) - 1.0, "expm1 series");
      Near (Math.Exp_M1 (-0.5), Math.Exp (-0.5) - 1.0, "expm1 series negative");
      Near (Math.Exp_M1 (2.0), Math.Exp (2.0) - 1.0, "expm1 outside");
      Near (Math.Sin (Math.Pi / 6.0), 0.5, "sin nonzero");
      Near (Math.Cos (Math.Pi / 3.0), 0.5, "cos nonzero");
      Near (Math.Ln_1p (Tiny), Tiny, "ln1p small");
      Near (Math.Exp_M1 (Tiny), Tiny, "expm1 small");
      Near (Math.Ln_1p (-Tiny), -Tiny, "ln1p negative small");
      Near (Math.Exp_M1 (-Tiny), -Tiny, "expm1 negative small");
      Near (Math.Ln_Ratio (1.0 + Real'Model_Epsilon, 1.0),
        Real'Model_Epsilon, "near ratio");
      Near (Math.Hypot (Real'Last / 4.0, Real'Last / 4.0),
        (Real'Last / 4.0) * Math.Sqrt (2.0), "hypot large");
      Near (Math.Hypot (Real'Model_Small, Real'Model_Small),
        Real'Model_Small * Math.Sqrt (2.0), "hypot small");
      Assert (Math.Hypot (0.0, 0.0) = 0.0, "hypot zero");
      Assert (Math.Minimum (1.0, 2.0) = 1.0
        and Math.Maximum (2.0, 1.0) = 2.0, "min/max");
   end Check_Float;

   generic
      type Real is digits <>;
   procedure Check_Plate_Replay (Path : String);
   procedure Check_Plate_Replay (Path : String) is
      package Plates is new Generic_Plate (Real);
      package Replay is new Fixtures.Replays (Real);
      function Cast is new Ada.Unchecked_Conversion
        (Interfaces.Unsigned_64, Long_Float);
      function Evaluate (R : Fixtures.Row) return Replay.Outcome is
         function Arg (I : Positive) return Real is
            N : constant Fixtures.Number := R.Args (I);
         begin
            return (if N.Kind = Fixtures.Finite then Real (N.Value)
                    else Real (Cast (16#7ff8_0000_0000_0000#)));
         end Arg;
         P : constant Plates.Plate_Result :=
           Plates.New_Plate (Arg (1), Arg (2), Arg (3));
         Got : Replay.Outcome;
      begin
         if P.Failed then
            Got.Failure := P.Failure;
         else
            Got.Length := 1;
            Got.Data (0) := P.Value.D;
         end if;
         return Got;
      end Evaluate;
      Stats : constant Replay.Report :=
        Replay.Replay (Path, "plate", "-", Evaluate'Access);
   begin
      --  Given real plate results, replay accepts every O and error row.
      Assert (Stats.Rows = 13 and Stats.Error_Rows = 6
        and Stats.Failures = 0, "actual plate replay");
   end Check_Plate_Replay;

   procedure Run (F : in out Fixture) is
      pragma Unreferenced (F);
      procedure Plate_Single is new Check_Plate_Replay (Float);
      procedure Plate_Double is new Check_Plate_Replay (Long_Float);
      procedure Float_Math is new Check_Float (Float);
      procedure Long_Math is new Check_Float (Long_Float);
      procedure Single is new Check_Replay (Float);
      procedure Double is new Check_Replay (Long_Float);
   begin
      Plate_Single ("tests/fixtures/cases_f32.tsv");
      Plate_Double ("tests/fixtures/cases.tsv");
      Float_Math;
      Long_Math;
      Test_Reader;
      Test_Reader_Edges;
      Single ("tests/fixtures/cases_f32.tsv");
      Double ("tests/fixtures/cases.tsv");
   end Run;
end Fixture_Tests;
