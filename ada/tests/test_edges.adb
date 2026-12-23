with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Annular_Edges;
with Ricemath_Plates_Shells.Levy_Edges;

--  Replays tests/data/annular_edges.tsv and tests/data/levy_edges.tsv in
--  place and checks one invalid input for each function.
procedure Test_Edges with SPARK_Mode => Off is  --  Test IO and float math.
   package Plates is new Generic_Plate (Long_Float);
   package Annular is new Ricemath_Plates_Shells.Annular_Edges
     (Long_Float, Plates);
   package Levy is new Ricemath_Plates_Shells.Levy_Edges
     (Long_Float, Plates);
   Tab : constant Character := Character'Val (9);

   type Fields is array (1 .. 12) of Unbounded_String;

   procedure Split (Line : String; Sep : Character; F : out Fields;
                    Count : out Natural)
   is
      Start : Positive := Line'First;
   begin
      F := [others => Null_Unbounded_String];
      Count := 0;
      for I in Line'Range loop
         if Line (I) = Sep then
            Count := Count + 1;
            F (Count) := To_Unbounded_String (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Count := Count + 1;
      F (Count) := To_Unbounded_String (Line (Start .. Line'Last));
   end Split;

   function Num (U : Unbounded_String) return Long_Float
   is (Long_Float'Value (To_String (U)));

   procedure Check (Cond : Boolean; Text : String) is
   begin
      if not Cond then
         Ada.Text_IO.Put_Line ("FAIL " & Text);
         raise Program_Error with Text;
      end if;
   end Check;

   function Annular_Edge_Of (S : String) return Annular.Annular_Edge
   is (if S = "ss" then Annular.Simply_Supported_Edge
       elsif S = "clamped" then Annular.Clamped_Edge
       elsif S = "guided" then Annular.Guided_Edge
       else Annular.Free_Edge);

   function Levy_Edge_Of (S : String) return Levy.Levy_Edge
   is (if S = "ss" then Levy.Simply_Supported_Edge
       elsif S = "clamped" then Levy.Clamped_Edge
       else Levy.Free_Edge);

   procedure Each_Row (Path : String; Visit : not null access procedure
                       (F : Fields))
   is
      File   : Ada.Text_IO.File_Type;
      Header : Boolean := True;
      F      : Fields;
      Count  : Natural;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if Header then
                  Header := False;
               else
                  Split (Line, Tab, F, Count);
                  Visit (F);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Each_Row;

   Rows : Natural := 0;

   procedure Annular_Row (F : Fields) is
      A     : Fields;
      N     : Natural;
      E     : Fields;
      Count : Natural;
      Pl    : Plates.Plate_Result;
      Got   : Annular.Edge_Result;
      Index : constant Natural := Natural'Value (To_String (F (5)));
      Eps   : constant Long_Float := Long_Float'Epsilon;
   begin
      Split (To_String (F (4)), ',', A, N);
      Split (To_String (F (2)), ',', E, Count);
      Pl := Plates.New_Plate (Num (A (1)), Num (A (2)), Num (A (3)));
      declare
         Edges : constant Annular.Edge_Pair :=
           [Annular_Edge_Of (To_String (E (1))),
            Annular_Edge_Of (To_String (E (2)))];
      begin
         if To_String (F (1)) = "annular_ring" then
            Got := Annular.Annular_Ring
              (Pl.Value, Edges, Num (A (4)), Num (A (5)), Num (A (6)),
               Num (A (7)), Num (A (8)));
         else
            Got := Annular.Annular_Uniform_Edges
              (Pl.Value, Edges, Num (A (4)), Num (A (5)), Num (A (6)),
               Num (A (8)));
         end if;
      end;
      Check (not Got.Failed, "annular row failed: " & To_String (F (4)));
      Check
        (abs (Got.Value (Index) - Num (F (7)))
         <= Num (F (9)) * Eps * Num (F (8)),
         "annular value " & To_String (F (1)) & " " & To_String (F (4))
         & " index" & Index'Image);
      Rows := Rows + 1;
   end Annular_Row;

   procedure Levy_Row (F : Fields) is
      A     : Fields;
      N     : Natural;
      Pl    : Plates.Plate_Result;
      Got   : Levy.Levy_Result;
      Index : constant Natural := Natural'Value (To_String (F (8)));
      Edges : constant Levy.Levy_Edge_Pair :=
        [Levy_Edge_Of (To_String (F (2))), Levy_Edge_Of (To_String (F (3)))];
      Size  : Levy.Pair;
      At_P  : constant Levy.Pair := [Num (F (5)), Num (F (6))];
      Terms : constant Natural := Natural'Value (To_String (F (7)));
   begin
      Split (To_String (F (4)), ',', A, N);
      Pl := Plates.New_Plate (Num (A (1)), Num (A (2)), Num (A (3)));
      Size := [Num (A (4)), Num (A (5))];
      if To_String (F (1)) = "uniform" then
         Got := Levy.Levy_Edges_Uniform
           (Pl.Value, Edges, Size, Num (A (6)), At_P, Terms);
      elsif To_String (F (1)) = "hydrostatic" then
         Got := Levy.Levy_Edges_Hydrostatic
           (Pl.Value, Edges, Size, [Num (A (6)), Num (A (7))], At_P, Terms);
      else
         Got := Levy.Levy_Edges_Point
           (Pl.Value, Edges, Size, Num (A (6)), [Num (A (7)), Num (A (8))],
            At_P, Terms);
      end if;
      Check (not Got.Failed, "levy row failed: " & To_String (F (4)));
      Check
        (abs (Got.Value (Index) - Num (F (9))) <= 1.0e-10 * Num (F (10)),
         "levy value " & To_String (F (1)) & " " & To_String (F (4)));
      Rows := Rows + 1;
   end Levy_Row;

   function Name_Of (E : Error) return String
   is (E.Name (1 .. E.Name_Length));

   Pl     : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;
   Nan    : constant Long_Float := Long_Float'Last * 2.0;
   AE     : constant Annular.Edge_Pair :=
     [Annular.Clamped_Edge, Annular.Free_Edge];
   LE     : constant Levy.Levy_Edge_Pair :=
     [Levy.Free_Edge, Levy.Clamped_Edge];
   Ok_Sz  : constant Levy.Pair := [2.0, 3.0];
   At_Ok  : constant Levy.Pair := [1.0, 0.5];
begin
   Each_Row ("../tests/data/annular_edges.tsv", Annular_Row'Access);
   Check (Rows > 1000, "annular rows" & Rows'Image);
   Rows := 0;
   Each_Row ("../tests/data/levy_edges.tsv", Levy_Row'Access);
   Check (Rows > 1000, "levy rows" & Rows'Image);

   --  Given invalid inputs, when called, then the error names the argument.
   Check (Name_Of (Annular.Annular_Uniform_Edges
            (Pl, [Annular.Free_Edge, Annular.Guided_Edge], 1.0, 0.2, 1.0,
             0.5).Failure) = "edges", "edges");
   Check (Name_Of (Annular.Annular_Uniform_Edges
            (Pl, AE, 1.0, 1.0, 1.0, 0.5).Failure) = "b", "b");
   Check (Name_Of (Annular.Annular_Uniform_Edges
            (Pl, AE, 1.0, 0.2, Nan, 0.5).Failure) = "q", "q");
   Check (Name_Of (Annular.Annular_Ring
            (Pl, AE, 1.0, 0.2, 1.0, 1.5, 0.5).Failure) = "c", "c");
   Check (Name_Of (Levy.Levy_Edges_Uniform
            (Pl, LE, [0.0, 3.0], 1.0, At_Ok, 5).Failure) = "size", "size");
   Check (Name_Of (Levy.Levy_Edges_Uniform
            (Pl, LE, Ok_Sz, 1.0, At_Ok, 0).Failure) = "terms", "terms");
   Check (Name_Of (Levy.Levy_Edges_Hydrostatic
            (Pl, LE, Ok_Sz, [0.0, Nan], At_Ok, 5).Failure) = "q", "hq");
   Check (Name_Of (Levy.Levy_Edges_Point
            (Pl, LE, Ok_Sz, 1.0, [1.0, 1.5], At_Ok, 5).Failure)
          = "load_at", "load_at");
   Ada.Text_IO.Put_Line ("Test_Edges passed");
end Test_Edges;
