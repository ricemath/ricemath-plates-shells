with Ada.Containers.Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Plates_Example;

package body Test_Docs is
   use type Ada.Containers.Count_Type;

   package Line_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);
   subtype Lines is Line_Vectors.Vector;

   Doc_Path : constant String := "docs/ada.md";
   Src_Path : constant String := "ada/examples/plates_example.adb";

   function Load (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Load;

   --  The lines of the fenced block that follows the marker line.
   procedure Block
     (Doc : Lines; Marker : String; Found : out Lines; First : out Positive)
   is
      I : Positive := 1;
   begin
      while I <= Natural (Doc.Length) and then To_String (Doc (I)) /= Marker
      loop
         I := I + 1;
      end loop;
      Assert (I < Natural (Doc.Length), Doc_Path & " has no line " & Marker);
      First := I + 2;
      I := First;
      while To_String (Doc (I)) /= "```" loop
         Found.Append (Doc (I));
         I := I + 1;
      end loop;
   end Block;

   procedure Same (Doc, Want : Lines; First : Positive; What : String) is
      Img : constant String := Positive'Image (First);
   begin
      Assert
        (Doc.Length = Want.Length,
         What & ": " & Doc_Path & " block from line" & Img
         & " has another line count");
      for K in 1 .. Natural (Doc.Length) loop
         Assert
           (Doc (K) = Want (K),
            Doc_Path & " line" & Positive'Image (First + K - 1)
            & " differs. Document: " & To_String (Doc (K))
            & " Program: " & To_String (Want (K)));
      end loop;
   end Same;

   procedure Check_Example is
      Doc   : constant Lines := Load (Doc_Path);
      Code  : Lines;
      Shown : Lines;
      Got   : Lines;
      First : Positive;

      procedure Collect (Text : String) is
      begin
         Got.Append (To_Unbounded_String (Text));
      end Collect;
   begin
      Block (Doc, "<!-- example code: " & Src_Path & " -->", Code, First);
      Same (Code, Load (Src_Path), First, "example code");
      Block (Doc, "<!-- expected output of " & Src_Path & " -->", Shown, First);
      Plates_Example.Run (Collect'Access);
      Same (Shown, Got, First, "example output");
   end Check_Example;

   Packages : constant array (1 .. 11) of access constant String :=
     [new String'("annular"), new String'("annular_edges"),
      new String'("circular"), new String'("circular_load"),
      new String'("circular_offcentre"),
      new String'("cylinder_edge"), new String'("dome"), new String'("levy"),
      new String'("levy_edges"), new String'("membrane"),
      new String'("navier")];

   --  Check that the section of one function holds the parts of the page.
   procedure Check_One (Doc : Lines; Name : String) is
      Head : constant String := "### `" & Name & "`";
      Found : Boolean := False;
      Call  : Boolean := False;
      Fail  : Boolean := False;
      Show  : Boolean := False;
   begin
      for L of Doc loop
         declare
            T : constant String := To_String (L);
         begin
            if T = Head then
               Found := True;
            elsif Found and then T'Length > 3
              and then T (T'First .. T'First + 3) = "### "
            then
               exit;
            elsif Found then
               Call := Call or else T = "**Ada call:**";
               Fail := Fail or else (T'Length >= 18
                 and then T (T'First .. T'First + 17) = "**It fails when:**");
               Show := Show or else T = "**Example:**";
            end if;
         end;
      end loop;
      Assert (Found, Doc_Path & " has no section " & Head);
      Assert (Call and Fail and Show, Doc_Path & ": section " & Head
              & " lacks the call, the errors or the example");
   end Check_One;

   procedure Check_Names is
      Doc : constant Lines := Load (Doc_Path);
   begin
      Check_One (Doc, "New_Plate");
      for P of Packages loop
         declare
            Spec : constant Lines :=
              Load ("ada/src/ricemath_plates_shells-" & P.all & ".ads");
         begin
            for L of Spec loop
               declare
                  T : constant String := To_String (L);
                  Stop : Natural;
               begin
                  if T'Length > 12 and then T (1 .. 12) = "   function " then
                     Stop := Ada.Strings.Fixed.Index (T, " ", 13);
                     Check_One
                       (Doc, T (13 .. (if Stop = 0 then T'Last else Stop - 1)));
                  end if;
               end;
            end loop;
         end;
      end loop;
   end Check_Names;

end Test_Docs;
