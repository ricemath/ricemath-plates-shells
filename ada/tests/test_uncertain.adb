with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Plates_Shells;          use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Circular;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells.Membrane;
with Ricemath_Plates_Shells.Dome;
with Ricemath_Plates_Shells.Uncertain; use Ricemath_Plates_Shells.Uncertain;

package body Test_Uncertain is
   package Strings is new Ada.Containers.Indefinite_Vectors (Positive, String);
   package Math is new Ricemath_Plates_Shells.Generic_Float (Long_Float);
   package Plates is new Ricemath_Plates_Shells.Generic_Plate (Long_Float);
   package Plain_Membrane is new Ricemath_Plates_Shells.Membrane
     (Long_Float, Math);
   package Plain_Dome is new Ricemath_Plates_Shells.Dome (Long_Float, Math);
   package Plain_Circular is new Ricemath_Plates_Shells.Circular
     (Long_Float, Plates);
   use Plain_Membrane, Plain_Dome, Plain_Circular;

   Tab : constant Character := Character'Val (9);
   subtype Row_Numbers is Long_Float;
   type Numbers is array (1 .. 9) of Row_Numbers;

   function Split (Text : String; Sep : Character) return Strings.Vector is
      Result : Strings.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;

   function Parse (Text : String) return Numbers is
      Parts  : constant Strings.Vector := Split (Text, ',');
      Result : Numbers := [others => 0.0];
   begin
      for I in 1 .. Natural (Parts.Length) loop
         Result (I) := Long_Float'Value (Parts (I));
      end loop;
      return Result;
   end Parse;

   function Close (X, Y, Rel : Long_Float) return Boolean
   is (abs (X - Y) <= Rel * Long_Float'Max (abs X, abs Y) + 1.0e-13);

   --  The functions that have an uncertain form in this package.
   --  plate::new is covered: every plate function takes a Measured_Plate.
   function Has_Uncertain_Form (Name : String) return Boolean
   is (Name in "circular_uniform" | "annular_uniform" | "annular_inner_load"
         | "circular_point" | "circular_patch" | "spherical_dome_weight"
         | "spherical_dome_snow" | "conical_roof_weight" | "sphere_pressure"
         | "cylinder_pressure" | "cone_pressure" | "ellipsoid_pressure"
         | "torus_pressure");

   function Call
     (Name : String; Support : Edge; N : Numbers; S : Numbers)
      return Uncertain_Result
   is
      function M (I : Positive) return Measured is (N (I), S (I));
      Pl : constant Measured_Plate := (M (1), M (2), M (3));
   begin
      if Name = "circular_uniform" then
         return Circular_Uniform (Pl, Support, M (4), M (5), M (6));
      elsif Name = "annular_uniform" then
         return Annular_Uniform (Pl, Support, M (4), M (5), M (6), M (7));
      elsif Name = "annular_inner_load" then
         return Annular_Inner_Load (Pl, Support, M (4), M (5), M (6), M (7));
      elsif Name = "circular_point" then
         return Circular_Point (Pl, Support, M (4), M (5), M (6));
      elsif Name = "circular_patch" then
         return Circular_Patch (Pl, Support, M (4), M (5), M (6), M (7));
      elsif Name = "spherical_dome_weight" then
         return Spherical_Dome_Weight (M (1), M (2), M (3));
      elsif Name = "spherical_dome_snow" then
         return Spherical_Dome_Snow (M (1), M (2), M (3));
      elsif Name = "conical_roof_weight" then
         return Conical_Roof_Weight (M (1), M (2), M (3));
      elsif Name = "sphere_pressure" then
         return Sphere_Pressure (M (1), M (2));
      elsif Name = "cylinder_pressure" then
         return Cylinder_Pressure (M (1), M (2));
      elsif Name = "cone_pressure" then
         return Cone_Pressure (M (1), M (2), M (3));
      elsif Name = "ellipsoid_pressure" then
         return Ellipsoid_Pressure (M (1), M (2), M (3), M (4));
      else
         return Torus_Pressure (M (1), M (2), M (3), M (4));
      end if;
   end Call;

   procedure Check_Scope is
      File  : Ada.Text_IO.File_Type;
      Found : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "docs/uncertainty-scope.md");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Mark : constant Natural :=
              Ada.Strings.Fixed.Index (Line, "` | In scope |");
         begin
            if Line'Length > 3 and then Line (Line'First .. Line'First + 2) = "| `"
              and then Mark > 0
            then
               declare
                  Full  : constant String := Line (Line'First + 3 .. Mark - 1);
                  Colon : constant Natural := Ada.Strings.Fixed.Index (Full, "::");
                  Name  : constant String := Full (Colon + 2 .. Full'Last);
               begin
                  Found := Found + 1;
                  Assert (Full = "plate::new" or else Has_Uncertain_Form (Name),
                          "no uncertain form in Ada: " & Full);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found >= 14, "scope table read");
   end Check_Scope;

   procedure Check_Reference is
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
      Seen : Strings.Vector;
   begin
      Check_Scope;
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Line (Line'First .. Line'First + 7) /= "function"
            then
               declare
                  F : constant Strings.Vector := Split (Line, Tab);
                  Name : constant String := F (1);
               begin
                  if Name /= "plate" then
                     declare
                        N : constant Numbers := Parse (F (3));
                        S : constant Numbers := Parse (F (4));
                        K : constant Positive := Positive'Value (F (5)) + 1;
                        G : constant Numbers := Parse (F (7));
                        R : constant Uncertain_Result :=
                          Call (Name, (if F (2) = "ss" then Simply_Supported else Clamped), N, S);
                        Count : constant Natural :=
                          Natural (Split (F (3), ',').Length);
                     begin
                        Assert (Has_Uncertain_Form (Name), "no form " & Name);
                        Assert (not R.Failed, "status of " & Name);
                        Assert (Close (Value (R, K), Long_Float'Value (F (6)), 1.0e-12),
                                "value of " & Name);
                        Assert (Close (Std_Dev (R, K), Long_Float'Value (F (8)), 1.0e-9),
                                "std_dev of " & Name);
                        for I in 1 .. Count loop
                           Assert (Close (R.Gradient (K, I), G (I), 1.0e-9),
                                   "gradient of " & Name);
                        end loop;
                        Rows := Rows + 1;
                        if not Seen.Contains (Name) then
                           Seen.Append (Name);
                        end if;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 70, "too few reference rows");
      Assert (Natural (Seen.Length) = 13, "every function has rows");
   end Check_Reference;

   procedure Check_Behaviour is
      --  Plain calls with plain literals: no qualified expression needed.
      Plain : constant Membrane_Result := Sphere_Pressure (3.0, 2.0);
      Unc   : constant Uncertain_Result :=
        Sphere_Pressure (Exact (3.0), Exact (2.0));
      Snow  : constant Uncertain_Result :=
        Spherical_Dome_Snow
          (Exact (1.0), Exact (2.0), (Value => 1.5707, Std_Dev => 0.01));
      Bad   : constant Uncertain_Result :=
        Sphere_Pressure ((3.0, -1.0), Exact (2.0));
      Out_Of_Range : constant Uncertain_Result :=
        Sphere_Pressure (Exact (3.0), Exact (-2.0));
      Dome_Plain : constant Dome_Result :=
        Spherical_Dome_Snow (1.0, 2.0, 0.5);
   begin
      Assert (not Plain.Failed and then not Unc.Failed, "status");
      Assert (Plain.Value (0) = Value (Unc, 1), "value has the plain bits");
      Assert (Std_Dev (Unc, 1) = 0.0, "exact inputs give std_dev 0");
      Assert (not Dome_Plain.Failed, "plain dome call");
      Assert (not Snow.Failed, "near_limit is not a failure");
      Assert (Note (Snow, 1) = Near_Limit, "near_limit note");
      Assert (Image (Snow, 1) = "near_limit: phi", "note text: " & Image (Snow, 1));
      Assert (Bad.Failed, "negative std_dev is an error");
      Assert (Out_Of_Range.Failed, "nominal outside the range is an error");
      declare
         Wrong : constant Uncertain_Result :=
           Sphere_Pressure (Exact (3.0), Exact (2.0), [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      begin
         Assert (Wrong.Failed, "a correlation matrix of the wrong size is an error");
      end;
      declare
         Right : constant Uncertain_Result :=
           Sphere_Pressure ((3.0, 0.1), (2.0, 0.1), [[1.0, 0.5], [0.5, 1.0]]);
      begin
         Assert (not Right.Failed and then Std_Dev (Right, 1) > 0.0, "correlation");
      end;
   end Check_Behaviour;

end Test_Uncertain;
