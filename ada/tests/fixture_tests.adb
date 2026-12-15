with Ada.Exceptions;
with Ada.IO_Exceptions;
with Ada.Strings.Unbounded;  use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;       use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;

package body Fixture_Tests is
   use type Fixtures.Number_Kind;
   --  Independent row count. This follows the Go reader comment/header rules.
   function Go_Row_Count (Path : String) return Natural is
      File        : Ada.Text_IO.File_Type;
      Count       : Natural := 0;
      Have_Header : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               if Have_Header then
                  Count := Count + 1;
               else
                  Have_Header := True;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Count;
   end Go_Row_Count;

   procedure Test_Reader (F : in out Fixture) is
      pragma Unreferenced (F);
      Count, Go_Count : Natural := 0;
      procedure Visit (R : Fixtures.Row) is
      begin
         Assert (R.Line > 0, "physical line number");
         Count := Count + 1;
      end Visit;
   begin
      --  Given both fixture files, reading them must match the Go reader data.
      for Single in Boolean loop
         declare
            Name : constant String :=
              (if Single then "cases_f32.tsv" else "cases.tsv");
         begin
            Count := 0;
            Fixtures.Read ("go/testdata/fixtures/" & Name, Visit'Access);
            Go_Count := Go_Row_Count ("go/testdata/fixtures/" & Name);
            Assert (Count = Go_Count, "independent Go row count: " & Name);
            Count := 0;
            Fixtures.Read ("tests/fixtures/" & Name, Visit'Access);
            Assert (Count = Go_Count and Count > 0, "Go row count: " & Name);
         end;
      end loop;
      Assert
        (Fixtures.Parse_Number ("nan").Kind = Fixtures.Not_A_Number,
         "nan token");
      Assert
        (Fixtures.Parse_Number ("inf").Kind = Fixtures.Positive_Infinity,
         "infinity token");
      Assert
        (Fixtures.Parse_Number ("-inf").Kind = Fixtures.Negative_Infinity,
         "negative infinity token");
      Assert
        (Fixtures.Parse_Number ("-").Kind = Fixtures.Missing, "missing token");
   end Test_Reader;

   procedure Test_Bad_Row (F : in out Fixture) is
      pragma Unreferenced (F);
      File : Ada.Text_IO.File_Type;
      procedure Visit (R : Fixtures.Row) is
         pragma Unreferenced (R);
      begin
         Assert (False, "bad row must not reach callback");
      end Visit;
      procedure Reject (R : Fixtures.Row) is
         pragma Unreferenced (R);
      begin
         raise Constraint_Error with "callback failure";
      end Reject;
   begin
      --  Given a malformed row, reading it must report its physical line.
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, Fixtures.Header);
      Ada.Text_IO.Put_Line (File, "too few fields");
      Ada.Text_IO.Close (File);
      begin
         Fixtures.Read ("target/ada/bad.tsv", Visit'Access);
         Assert (False, "bad row accepted");
      exception
         when E : Ada.IO_Exceptions.Data_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (E)
               = "target/ada/bad.tsv line 3: invalid fixture row",
               "error names line");
      end;
      begin
         Fixtures.Read ("tests/fixtures/cases.tsv", Reject'Access);
         Assert (False, "callback exception swallowed");
      exception
         when E : Constraint_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (E) = "callback failure",
               "callback error must not become a parse error");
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
               return
                 (Length  => 0,
                  Data    => [others => 0.0],
                  Failure =>
                    Invalid
                      ((case I is
                          when 1      => "e",
                          when 2      => "h",
                          when others => "nu"),
                       "not finite"));
            end if;
         end loop;
         P :=
           Plates.New_Plate
             (Real (R.Args (1).Value),
              Real (R.Args (2).Value),
              Real (R.Args (3).Value));
         if P.Failed then
            return
              (Length => 0, Data => [others => 0.0], Failure => P.Failure);
         end if;
         return
           (Length  => 1,
            Data    => [0 => P.Value.D, others => 0.0],
            Failure => (Kind => Ok));
      end Evaluate;
      function Wrong (R : Fixtures.Row) return Replay.Outcome is
         pragma Unreferenced (R);
      begin
         return
           (Length => 1, Data => [others => 42.0], Failure => (Kind => Ok));
      end Wrong;
      Good : constant Replay.Report :=
        Replay.Replay (Path, "plate", "-", Evaluate'Access);
      Bad  : constant Replay.Report :=
        Replay.Replay (Path, "plate", "-", Wrong'Access);
   begin
      Assert
        (Good.Rows = 13 and Good.Error_Rows = 6 and Good.Failures = 0,
         "plate replay");
      Assert (Bad.Failures > 0, "reject wrong values and missing errors");
   end Check_Replay;

   procedure Test_Comparison (F : in out Fixture) is
      pragma Unreferenced (F);
      package Replay is new Fixtures.Replays (Long_Float);
      Checked : Boolean := False;
      procedure Visit (R : Fixtures.Row) is
         C     : Fixtures.Row := R;
         S     : Replay.Report;
         Got   : Replay.Outcome;
         Bound : Long_Float;
      begin
         if Checked or else To_String (R.Error_Name) /= "-" then
            return;
         end if;
         Checked := True;
         Got.Length := R.Index + 1;
         Got.Data (R.Index) := R.Oracle.Value;
         Replay.Compare (R, Got, S);
         Assert (S.Failures = 0, "oracle value accepted");
         Bound := R.K.Value * Long_Float'Model_Epsilon * R.Scale.Value;
         Got.Data (R.Index) := R.Oracle.Value + Bound / 2.0;
         Replay.Compare (R, Got, S);
         Assert (S.Failures = 0, "inside O bound accepted");
         Got.Data (R.Index) := R.Oracle.Value + Bound * 2.0;
         Replay.Compare (R, Got, S);
         Assert (S.Failures = 1, "outside O bound rejected");
         C.X := R.Oracle;
         Got.Data (R.Index) := R.Oracle.Value;
         Replay.Compare (C, Got, S);
         Assert (S.X_Rows = 1 and S.Failures = 1, "X value checked");
         Got.Data (R.Index) := R.Oracle.Value + Bound * 2.0;
         Replay.Compare (C, Got, S);
         Assert (S.X_Rows = 2 and S.Failures = 3, "O and X reject");
         Got.Length := 0;
         Replay.Compare (C, Got, S);
         Assert (S.Failures = 4, "short result rejected");
         C.Error_Name := To_Unbounded_String ("InvalidInput:e");
         Got.Failure := Invalid ("h", "test");
         Replay.Compare (C, Got, S);
         Assert (S.Failures = 5, "wrong error field rejected");
         Got.Failure := Invalid ("e", "test");
         Replay.Compare (C, Got, S);
         Assert (S.Failures = 5 and S.Error_Rows = 2, "error field accepted");
      end Visit;
   begin
      --  Given a generated row, the comparison rejects values outside each bound.
      Fixtures.Read ("tests/fixtures/cases.tsv", Visit'Access);
      Assert (Checked, "comparison row found");
   end Test_Comparison;

   procedure Test_Reader_Edges (F : in out Fixture) is
      pragma Unreferenced (F);
      Input, Output : Ada.Text_IO.File_Type;
      Seen          : Boolean := False;
      procedure Visit (R : Fixtures.Row) is
      begin
         Assert (R.Args.Is_Empty, "empty arguments preserved");
         Assert (R.Line = 3, "CRLF physical line");
         Seen := True;
      end Visit;
   begin
      --  Given a generated row with empty args and CRLF, the reader keeps it.
      Ada.Text_IO.Open
        (Input, Ada.Text_IO.In_File, "tests/fixtures/cases.tsv");
      Ada.Text_IO.Create
        (Output, Ada.Text_IO.Out_File, "target/ada/edges.tsv");
      Ada.Text_IO.Put_Line (Output, "# comment" & Character'Val (13));
      Ada.Text_IO.Put_Line (Output, Fixtures.Header & Character'Val (13));
      while not Ada.Text_IO.End_Of_File (Input) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (Input);
            Tabs : Natural := 0;
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then Line /= Fixtures.Header
            then
               for Ch of Line loop
                  if Ch = Fixtures.Tab then
                     Tabs := Tabs + 1;
                  end if;
                  if Tabs /= 3 or Ch = Fixtures.Tab then
                     Ada.Text_IO.Put (Output, Ch);
                  end if;
               end loop;
               Ada.Text_IO.Put_Line (Output, "" & Character'Val (13));
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (Input);
      Ada.Text_IO.Close (Output);
      Fixtures.Read ("target/ada/edges.tsv", Visit'Access);
      Assert (Seen, "empty arguments row visited");
   end Test_Reader_Edges;

   procedure Test_Replay (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      --  Given both float types, replay accepts valid values and rejects errors.
      declare
         procedure Single is new Check_Replay (Float);
         procedure Double is new Check_Replay (Long_Float);
      begin
         Single ("tests/fixtures/cases_f32.tsv");
         Double ("tests/fixtures/cases.tsv");
      end;
   end Test_Replay;
end Fixture_Tests;
