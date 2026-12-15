with Ada.Containers.Indefinite_Vectors;
with Ada.IO_Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Fixtures is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);

   function Split (Text : String; Separator : Character) return Fields.Vector
   is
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
   begin
      if Text = "-" then
         return (Missing, 0.0);
      elsif Text = "nan" then
         return (Not_A_Number, 0.0);
      elsif Text = "inf" then
         return (Positive_Infinity, 0.0);
      elsif Text = "-inf" then
         return (Negative_Infinity, 0.0);
      end if;
      return (Finite, Long_Float'Value (Text));
   end Parse_Number;

   function Parse_Row (Text : String; Line : Positive) return Row is
      F : constant Fields.Vector := Split (Text, Tab);
      R : Row;
   begin
      if Natural (F.Length) /= 10 then
         raise Ada.IO_Exceptions.Data_Error;
      end if;
      R.Function_Name := To_Unbounded_String (F (1));
      R.Method := To_Unbounded_String (F (2));
      R.Label_Name := To_Unbounded_String (F (3));
      if F (4) /= "" then
         for Part of Split (F (4), ',') loop
            R.Args.Append (Parse_Number (Part));
         end loop;
      end if;
      R.Index := Natural'Value (F (5));
      R.Error_Name := To_Unbounded_String (F (6));
      R.Oracle := Parse_Number (F (7));
      R.Scale := Parse_Number (F (8));
      R.K := Parse_Number (F (9));
      R.X := Parse_Number (F (10));
      R.Line := Line;
      if F (6) = "-" then
         if R.Oracle.Kind /= Finite
           or R.Scale.Kind /= Finite
           or R.K.Kind /= Finite
           or R.Scale.Value <= 0.0
           or R.K.Value < 16.0
         then
            raise Ada.IO_Exceptions.Data_Error;
         end if;
      elsif R.Oracle.Kind not in Missing | Not_A_Number
        or R.K.Kind not in Missing | Not_A_Number
        or R.X.Kind /= Missing
      then
         raise Ada.IO_Exceptions.Data_Error;
      end if;
      return R;
   end Parse_Row;

   procedure Read (Path : String; Visit : not null access procedure (R : Row))
   is
      File        : Ada.Text_IO.File_Type;
      Line        : Natural := 0;
      Have_Header : Boolean := False;
      R           : Row;
      procedure Bad_Row is
      begin
         raise Ada.IO_Exceptions.Data_Error
           with
             Path
             & " line "
             & Ada.Strings.Fixed.Trim (Line'Image, Ada.Strings.Both)
             & ": invalid fixture row";
      end Bad_Row;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Text : constant String :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = Character'Val (13)
               then Raw (Raw'First .. Raw'Last - 1)
               else Raw);
         begin
            Line := Line + 1;
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            elsif not Have_Header then
               if Text /= Header then
                  Bad_Row;
               end if;
               Have_Header := True;
            else
               begin
                  R := Parse_Row (Text, Line);
               exception
                  when Constraint_Error | Ada.IO_Exceptions.Data_Error =>
                     Bad_Row;
               end;
               Visit (R);
            end if;
         end;
      end loop;
      if not Have_Header then
         Bad_Row;
      end if;
      Ada.Text_IO.Close (File);
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   package body Replays is
      function Error_Matches
        (Want : Unbounded_String; Got : Ricemath_Plates_Shells.Error)
         return Boolean
      is
         use Ricemath_Plates_Shells;
      begin
         return
           Got.Kind = Invalid_Input
           and then To_String (Want)
                    = "InvalidInput:" & Got.Name (1 .. Got.Name_Length);
      end Error_Matches;

      procedure Compare (R : Row; Got : Outcome; Stats : in out Report) is
         use type Ricemath_Plates_Shells.Status_Kind;
         Eps      : constant Long_Float := Long_Float (Real'Model_Epsilon);
         Y, Bound : Long_Float;
      begin
         Stats.Rows := Stats.Rows + 1;
         if R.Error_Name /= "-" then
            Stats.Error_Rows := Stats.Error_Rows + 1;
            if not Error_Matches (R.Error_Name, Got.Failure) then
               Stats.Failures := Stats.Failures + 1;
            end if;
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
         if abs (Y - R.Oracle.Value) > Bound then
            Stats.Failures := Stats.Failures + 1;
         end if;
         if R.X.Kind = Finite then
            Stats.X_Rows := Stats.X_Rows + 1;
            if abs (Y - R.X.Value) > Bound + abs (R.X.Value - R.Oracle.Value)
            then
               Stats.Failures := Stats.Failures + 1;
            end if;
         end if;
      end Compare;

      function Replay
        (Path, Function_Name, Method : String;
         Evaluate                    :
           not null access function (R : Row) return Outcome) return Report
      is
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
