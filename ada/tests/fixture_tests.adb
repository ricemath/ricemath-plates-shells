with Ada.Exceptions;
with Ada.IO_Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO; use Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;

package body Fixture_Tests is
   use type Fixtures.Number_Kind;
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

   procedure Test_Reader (F : in out Fixture) is
      pragma Unreferenced (F);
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

   procedure Test_Bad_Row (F : in out Fixture) is
      pragma Unreferenced (F);
      File : File_Type;
      procedure Visit (R : Fixtures.Row) is
         pragma Unreferenced (R);
      begin
         Assert (False, "bad row reached callback");
      end Visit;
      procedure Reject (R : Fixtures.Row) is
         pragma Unreferenced (R);
      begin
         raise Constraint_Error with "callback failure";
      end Reject;
   begin
      --  Given a malformed row, reading reports its physical line.
      Create (File, Out_File, "target/ada/bad.tsv");
      Put_Line (File, "# comment");
      Put_Line (File, Fixtures.Header);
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
      begin
         Fixtures.Read ("tests/fixtures/cases.tsv", Reject'Access);
         Assert (False, "callback exception swallowed");
      exception
         when E : Constraint_Error =>
            Assert (Ada.Exceptions.Exception_Message (E) =
              "callback failure", "callback error preserved");
      end;
   end Test_Bad_Row;

   generic
      type Real is digits <>;
   procedure Check_Replay (Path : String);
   procedure Check_Replay (Path : String) is
      package Replay is new Fixtures.Replays (Real);
      package Plates is new Generic_Plate (Real);
      function Evaluate (R : Fixtures.Row) return Replay.Outcome is
         P : Plates.Plate_Result;
      begin
         for I in 1 .. 3 loop
            if R.Args (I).Kind /= Fixtures.Finite then
               return (Length => 0, Data => [others => 0.0], Failure =>
                 Invalid ((case I is when 1 => "e", when 2 => "h",
                           when others => "nu"), "not finite"));
            end if;
         end loop;
         P := Plates.New_Plate (Real (R.Args (1).Value),
           Real (R.Args (2).Value), Real (R.Args (3).Value));
         if P.Failed then
            return (Length => 0, Data => [others => 0.0], Failure => P.Failure);
         end if;
         return (Length => 1, Data => [0 => P.Value.D, others => 0.0],
                 Failure => (Kind => Ok));
      end Evaluate;
      function Wrong (R : Fixtures.Row) return Replay.Outcome is
         pragma Unreferenced (R);
      begin
         return (Length => 1, Data => [others => 42.0], Failure => (Kind => Ok));
      end Wrong;
      Good : constant Replay.Report :=
        Replay.Replay (Path, "plate", "-", Evaluate'Access);
      Bad : constant Replay.Report :=
        Replay.Replay (Path, "plate", "-", Wrong'Access);
   begin
      Assert (Good.Rows = 13 and Good.Error_Rows = 6 and Good.Failures = 0,
              "plate replay");
      Assert (Bad.Failures > 0, "reject wrong values and missing errors");
   end Check_Replay;

   procedure Test_Comparison (F : in out Fixture) is
      pragma Unreferenced (F);
      package Replay is new Fixtures.Replays (Long_Float);
      Checked : Boolean := False;
      procedure Visit (R : Fixtures.Row) is
         C : Fixtures.Row := R;
         S : Replay.Report;
         Got : Replay.Outcome;
         Bound : constant Long_Float :=
           R.K.Value * Long_Float'Model_Epsilon * R.Scale.Value;
         procedure Check (Failures : Natural) is
         begin
            Replay.Compare (C, Got, S);
            Assert (S.Failures = Failures, "comparison failures");
         end Check;
      begin
         if Checked or else R.Error_Name /= "-" then
            return;
         end if;
         Checked := True;
         Got.Length := R.Index + 1;
         Got.Data (R.Index) := R.Oracle.Value;
         Check (0);
         Got.Data (R.Index) := R.Oracle.Value + Bound / 2.0;
         Check (0);
         Got.Data (R.Index) := R.Oracle.Value + Bound * 2.0;
         Check (1);
         C.X := R.Oracle;
         Got.Data (R.Index) := R.Oracle.Value;
         Check (1);
         Got.Data (R.Index) := R.Oracle.Value + Bound * 2.0;
         Check (3);
         Assert (S.X_Rows = 2, "X checked");
         Got.Length := 0;
         Check (4);
         C.Error_Name := To_Unbounded_String ("InvalidInput:e");
         Got.Failure := Invalid ("h", "test");
         Check (5);
         Got.Failure := Invalid ("e", "test");
         Check (5);
         Assert (S.Error_Rows = 2, "error fields checked");
      end Visit;
   begin
      Fixtures.Read ("tests/fixtures/cases.tsv", Visit'Access);
      Assert (Checked, "comparison row found");
   end Test_Comparison;

   procedure Test_Reader_Edges (F : in out Fixture) is
      pragma Unreferenced (F);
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
   end Test_Reader_Edges;

   procedure Test_Replay (F : in out Fixture) is
      pragma Unreferenced (F);
      procedure Single is new Check_Replay (Float);
      procedure Double is new Check_Replay (Long_Float);
   begin
      Single ("tests/fixtures/cases_f32.tsv");
      Double ("tests/fixtures/cases.tsv");
   end Test_Replay;
end Fixture_Tests;
