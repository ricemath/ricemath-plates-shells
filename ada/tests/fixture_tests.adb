with Ada.Exceptions;
with Ada.IO_Exceptions;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;

package body Fixture_Tests is
   use type Fixtures.Number_Kind;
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
            Go_Count := Count;
            Count := 0;
            Fixtures.Read ("tests/fixtures/" & Name, Visit'Access);
            Assert (Count = Go_Count and Count > 0, "Go row count: " & Name);
         end;
      end loop;
      Assert (Fixtures.Parse_Number ("nan").Kind = Fixtures.Not_A_Number,
              "nan token");
      Assert (Fixtures.Parse_Number ("inf").Kind = Fixtures.Positive_Infinity,
              "infinity token");
      Assert (Fixtures.Parse_Number ("-inf").Kind = Fixtures.Negative_Infinity,
              "negative infinity token");
      Assert (Fixtures.Parse_Number ("-").Kind = Fixtures.Missing,
              "missing token");
   end Test_Reader;

   procedure Test_Bad_Row (F : in out Fixture) is
      pragma Unreferenced (F);
      File : Ada.Text_IO.File_Type;
      procedure Visit (R : Fixtures.Row) is
         pragma Unreferenced (R);
      begin
         Assert (False, "bad row must not reach callback");
      end Visit;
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
            Assert (Ada.Exceptions.Exception_Message (E) =
                      "target/ada/bad.tsv line 3: invalid fixture row",
                    "error names line");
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
               return (Length => 0, Data => [others => 0.0],
                       Failure => Invalid
                         ((case I is when 1 => "e", when 2 => "h",
                            when others => "nu"), "not finite"));
            end if;
         end loop;
         P := Plates.New_Plate
           (Real (R.Args (1).Value), Real (R.Args (2).Value),
            Real (R.Args (3).Value));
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
      Good : constant Replay.Report := Replay.Replay
        (Path, "plate", "-", Evaluate'Access);
      Bad : constant Replay.Report := Replay.Replay
        (Path, "plate", "-", Wrong'Access);
   begin
      Assert (Good.Rows = 13 and Good.Error_Rows = 6 and Good.Failures = 0,
              "plate replay");
      Assert (Bad.Failures > 0, "reject wrong values and missing errors");
   end Check_Replay;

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
