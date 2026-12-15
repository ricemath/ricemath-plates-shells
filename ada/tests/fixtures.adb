with Ada.Containers.Indefinite_Vectors;
with Ada.IO_Exceptions;
with Ada.Text_IO; use Ada.Text_IO;
package body Fixtures is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   function Split (Text : String; Separator : Character) return Fields.Vector is
      Result : Fields.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;
   function Parse_Number (Text : String) return Number is
     (if Text = "-" then (Missing, 0.0)
      elsif Text = "nan" then (Not_A_Number, 0.0)
      elsif Text = "inf" then (Positive_Infinity, 0.0)
      elsif Text = "-inf" then (Negative_Infinity, 0.0)
      else (Finite, Long_Float'Value (Text)));
   function Parse_Row (Text, Path : String; Line : Positive) return Row is
      F : constant Fields.Vector := Split (Text, Tab);
      R : Row;
      function U (I : Positive) return Unbounded_String is
        (To_Unbounded_String (F (I)));
      function N (I : Positive) return Number is (Parse_Number (F (I)));
   begin
      if Natural (F.Length) /= 10 then
         raise Ada.IO_Exceptions.Data_Error;
      end if;
      R := (Function_Name => U (1), Method => U (2), Label_Name => U (3),
        Error_Name => U (6), Index => Natural'Value (F (5)), Line => Line,
        Oracle => N (7), Scale => N (8), K => N (9), X => N (10), others => <>);
      if F (4) /= "" then
         for Part of Split (F (4), ',') loop
            R.Args.Append (Parse_Number (Part));
         end loop;
      end if;
      return R;
   exception
      when Constraint_Error | Ada.IO_Exceptions.Data_Error =>
         raise Ada.IO_Exceptions.Data_Error
           with Path & " line" & Line'Image & ": invalid fixture row";
   end Parse_Row;
   procedure Read (Path : String; Visit : not null access procedure (R : Row)) is
      File        : File_Type;
      Line        : Natural := 0;
      Have_Header : Boolean := False;
      R           : Row;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         declare
            Raw : constant String := Get_Line (File);
            Text : constant String := Raw
              (Raw'First .. Raw'Last - Boolean'Pos
                (Raw'Length > 0 and then Raw (Raw'Last) = Character'Val (13)));
         begin
            Line := Line + 1;
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            elsif not Have_Header then
               if Text /= Header then
                  raise Ada.IO_Exceptions.Data_Error
                    with Path & " line" & Line'Image & ": invalid header";
               end if;
               Have_Header := True;
            else
               R := Parse_Row (Text, Path, Line);
               Visit (R);
            end if;
         end;
      end loop;
      if not Have_Header then
         raise Ada.IO_Exceptions.Data_Error with Path & ": missing header";
      end if;
      Close (File);
   end Read;
   package body Replays is
      procedure Compare (R : Row; Got : Outcome; Stats : in out Report) is
         use type Ricemath_Plates_Shells.Status_Kind;
         Eps      : constant Long_Float := Long_Float (Real'Model_Epsilon);
         Y, Bound : Long_Float;
      begin
         Stats.Rows := Stats.Rows + 1;
         if R.Error_Name /= "-" then
            Stats.Error_Rows := Stats.Error_Rows + 1;
            Stats.Failures := Stats.Failures + Boolean'Pos
              (Got.Failure.Kind /= Ricemath_Plates_Shells.Invalid_Input
               or else R.Error_Name /= "InvalidInput:"
                 & Got.Failure.Name (1 .. Got.Failure.Name_Length));
            return;
         end if;
         if Got.Failure.Kind /= Ricemath_Plates_Shells.Ok
           or else R.Index >= Got.Length
           or else not Got.Data (R.Index)'Valid
         then
            Stats.Failures := Stats.Failures + 1;
            return;
         end if;
         Y := Long_Float (Got.Data (R.Index));
         Bound := R.K.Value * Eps * R.Scale.Value;
         Stats.Worst :=
           Long_Float'Max
             (Stats.Worst, abs (Y - R.Oracle.Value) / (Eps * R.Scale.Value));
         Stats.Failures := Stats.Failures
           + Boolean'Pos (abs (Y - R.Oracle.Value) > Bound);
         if R.X.Kind = Finite then
            Stats.X_Rows := Stats.X_Rows + 1;
            Stats.Failures := Stats.Failures + Boolean'Pos
              (abs (Y - R.X.Value) > Bound + abs (R.X.Value - R.Oracle.Value));
         end if;
      end Compare;
      function Replay (Path, Function_Name, Method : String;
        Evaluate : not null access function (R : Row) return Outcome)
        return Report is
         Stats : Report;
         procedure Visit (R : Row) is
         begin
            if R.Function_Name = Function_Name and R.Method = Method then
               Compare (R, Evaluate (R), Stats);
            end if;
         end Visit;
      begin
         Read (Path, Visit'Access);
         if Stats.Rows = 0 then
            raise Ada.IO_Exceptions.Data_Error with "no matching fixture rows";
         end if;
         return Stats;
      end Replay;
   end Replays;
end Fixtures;
