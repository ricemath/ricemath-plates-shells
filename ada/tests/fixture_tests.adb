with Ada.Exceptions;
with Ada.IO_Exceptions;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;

package body Fixture_Tests is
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

   procedure Test_Replay (F : in out Fixture) is
      pragma Unreferenced (F);
   begin
      Assert (False, "replay test awaits helper");
   end Test_Replay;
end Fixture_Tests;
