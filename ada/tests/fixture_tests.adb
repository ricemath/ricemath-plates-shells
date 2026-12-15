with Ada.Exceptions;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.IO_Exceptions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO; use Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;

package body Fixture_Tests with SPARK_Mode => Off is -- Test float arithmetic.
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
         declare
            Text : constant String := Get_Line (File);
         begin
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               Count := Count + 1;
            end if;
         end;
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
      type Mode is (Exact, Inside, Outside, Short, Wrong_Error);
      Current : Mode := Exact;
      function Evaluate (R : Fixtures.Row) return Replay.Outcome is
         function Arg (I : Positive) return Real is
           (if R.Args (I).Kind = Fixtures.Finite then Real (R.Args (I).Value)
            else Real (Cast (16#7ff8_0000_0000_0000#)));
         P : constant Plates.Plate_Result :=
           Plates.New_Plate (Arg (1), Arg (2), Arg (3));
         Got : Replay.Outcome;
         C : Fixtures.Row := R;
         S : Replay.Report;
         Bound : constant Long_Float :=
           R.K.Value * Long_Float (Real'Model_Epsilon) * R.Scale.Value;
      begin
         if P.Failed then
            Got.Failure := (if Current = Wrong_Error then
                            Invalid ("wrong", "test") else P.Failure);
         else
            Got.Length := (if Current = Short then 0 else R.Index + 1);
            Got.Data (R.Index) := P.Value.D + Real
              ((case Current is when Inside => Bound / 2.0,
                when Outside => Bound * 2.0, when others => 0.0));
            C.X := R.Oracle;
         end if;
         Replay.Compare (C, Got, S);
         Assert (S.Failures = (if P.Failed then
           (if Current = Wrong_Error then 1 else 0)
           elsif Current = Outside then 2
           elsif Current = Short then 1 else 0), "bounds/errors/length");
         return Got;
      end Evaluate;
   begin
      --  Given both precisions, replay accepts plates and rejects bad results.
      for M in Mode loop
         Current := M;
         declare
            S : constant Replay.Report :=
              Replay.Replay (Path, "plate", "-", Evaluate'Access);
         begin
            Assert (S.Rows = 13 and S.Error_Rows = 6, "replay counts");
            Assert ((S.Failures = 0) = (M in Exact | Inside), "failures");
         end;
      end loop;
   end Check_Replay;
   generic
      type Real is digits <>;
   procedure Check_Float;
   procedure Check_Float is
      package M is new Ricemath_Plates_Shells.Generic_Float (Real);
      Tiny : constant Real := Real'Model_Epsilon / 4.0;
      NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
      Inf : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
      type Pair is array (1 .. 2) of Real;
      type Pairs is array (Positive range <>) of Pair;
      Checks : constant Pairs :=
        [(M.Absolute (-2.0), 2.0), (M.Sqrt (4.0), 2.0), (M.Ln (1.0), 0.0),
         (M.Ln_1p (0.0), 0.0), (M.Hypot (3.0, 4.0), 5.0),
         (M.Exp (0.0), 1.0), (M.Exp_M1 (0.0), 0.0), (M.Sin (0.0), 0.0),
         (M.Cos (0.0), 1.0), (M.Ln_Ratio (1.0, 1.0), 0.0),
         (M.Ln_Ratio (8.0, 1.0), M.Ln (8.0)),
         (M.Exp (M.Ln (2.0)), 2.0), (M.Ln_1p (0.5), M.Ln (1.5)),
         (M.Exp_M1 (0.5), M.Exp (0.5) - 1.0),
         (M.Exp_M1 (-0.5), M.Exp (-0.5) - 1.0),
         (M.Exp_M1 (2.0), M.Exp (2.0) - 1.0),
         (M.Sin (M.Pi / 6.0), 0.5), (M.Cos (M.Pi / 3.0), 0.5),
         (M.Ln_1p (Tiny), Tiny), (M.Exp_M1 (Tiny), Tiny),
         (M.Ln_1p (-Tiny), -Tiny), (M.Exp_M1 (-Tiny), -Tiny),
         (M.Ln_Ratio (1.0 + Real'Model_Epsilon, 1.0), Real'Model_Epsilon),
         (M.Hypot (Real'Last / 4.0, Real'Last / 4.0),
          (Real'Last / 4.0) * M.Sqrt (2.0)),
         (M.Hypot (Real'Model_Small, Real'Model_Small),
          Real'Model_Small * M.Sqrt (2.0)), (M.Hypot (0.0, 0.0), 0.0)];
   begin
      --  Given the Go inputs and edge cases, helpers agree within 16 eps.
      for C of Checks loop
         Assert (abs (C (1) - C (2)) <=
           16.0 * Real'Model_Epsilon * abs C (2), "float helper");
      end loop;
      Assert (M.Is_NaN (NaN) and not M.Is_NaN (Inf)
        and not M.Is_Finite (NaN) and not M.Is_Finite (Inf)
        and M.Is_Finite (1.0), "classification");
      Assert (M.Is_NaN (M.Minimum (2.0, NaN))
        and M.Is_NaN (M.Maximum (2.0, NaN))
        and M.Minimum (NaN, 2.0) = 2.0 and M.Maximum (NaN, 2.0) = 2.0
        and M.Minimum (1.0, 2.0) = 1.0
        and M.Maximum (2.0, 1.0) = 2.0, "min/max");
   end Check_Float;
   procedure Run (F : in out Fixture) is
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
   end Run;
end Fixture_Tests;
