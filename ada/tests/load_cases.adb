with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells.Circular_Load;
with Ricemath_Plates_Shells.Cylinder_Edge;

package body Load_Cases is
   function Cast is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   package Plates is new Generic_Plate (Real);
   package Math is new Ricemath_Plates_Shells.Generic_Float (Real);
   package Load is new Ricemath_Plates_Shells.Circular_Load (Real, Plates, Math);
   package Shell is new Ricemath_Plates_Shells.Cylinder_Edge (Real, Plates, Math);
   package Replay is new Fixtures.Replays (Real);
   use type Fixtures.Number_Kind;
   NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
   Inf : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
   P   : constant Plates.Plate :=
     Plates.New_Plate (12.0, 1.0, 0.0).Value;
   Tol : constant Real := 32.0 * Real'Model_Epsilon;

   function Evaluate (R : Fixtures.Row) return Replay.Outcome is
      function Arg (I : Positive) return Real is
        (if R.Args (I).Kind = Fixtures.Finite then Real (R.Args (I).Value)
         elsif R.Args (I).Kind = Fixtures.Positive_Infinity then Inf
         elsif R.Args (I).Kind = Fixtures.Negative_Infinity then -Inf
         else NaN);
      Plate : constant Plates.Plate_Result :=
        Plates.New_Plate (Arg (1), Arg (2), Arg (3));
      Support : constant Edge :=
        (if R.Method = "ss" then Simply_Supported else Clamped);
      Got : Replay.Outcome;
      procedure Take_Load (V : Load.Load_Result) is
      begin
         if V.Failed then
            Got.Failure := V.Failure;
         else
            Got.Length := 5;
            Got.Data := Replay.Values (V.Value);
         end if;
      end Take_Load;
   begin
      if Plate.Failed then
         Got.Failure := Plate.Failure;
      elsif R.Function_Name = "circular_point" then
         Take_Load (Load.Circular_Point
           (Plate.Value, Support, Arg (4), Arg (5), Arg (6)));
      elsif R.Function_Name = "circular_patch" then
         Take_Load (Load.Circular_Patch
           (Plate.Value, Support, Arg (4), Arg (5), Arg (6), Arg (7)));
      else
         declare
            V : constant Shell.Edge_Result := Shell.Cylinder_Edge
              (Plate.Value, Arg (4), Arg (5), Arg (6), Arg (7));
         begin
            if V.Failed then
               Got.Failure := V.Failure;
            else
               Got.Length := 4;
               for I in 0 .. 3 loop
                  Got.Data (I) := V.Value (I);
               end loop;
            end if;
         end;
      end if;
      return Got;
   end Evaluate;

   procedure Rows (Path, Name, Method : String; Count : Natural) is
      Stats : constant Replay.Report :=
        Replay.Replay (Path, Name, Method, Evaluate'Access);
   begin
      --  Given fixtures, when replayed, all values and error kinds pass.
      Assert (Stats.Rows = Count and Stats.Failures = 0,
              Name & " replay " & Method);
   end Rows;

   procedure Bad (Result : Load.Load_Result; Name : String) is
   begin
      Assert (Result.Failed and then Result.Failure.Name_Length = Name'Length
        and then Result.Failure.Name (1 .. Name'Length) = Name,
        "error name " & Name);
   end Bad;

   procedure Examples is
      Pi : constant Real := Math.Pi;
      A  : constant Load.Load_Result :=
        Load.Circular_Point (P, Clamped, 1.0, 4.0 * Pi, 1.0);
      B  : constant Load.Load_Result :=
        Load.Circular_Patch (P, Clamped, 1.0, 64.0, 1.0, 0.0);
      C  : constant Shell.Edge_Result :=
        Shell.Cylinder_Edge (P, 1.0, 2.0, -3.0, 0.0);
   begin
      --  Given the Rust doc examples, when evaluated, the values match.
      Assert (not A.Failed and then abs A.Value (0) <= Tol
        and then abs (A.Value (2) + 1.0) <= Tol
        and then abs A.Value (3) <= Tol
        and then abs (A.Value (4) + 2.0) <= Tol, "point example");
      Assert (not B.Failed and then abs (B.Value (0) - 1.0) <= Tol
        and then abs (B.Value (2) - 4.0) <= Tol
        and then abs (B.Value (3) - 4.0) <= Tol
        and then B.Value (4) = 0.0, "patch example");
      Assert (not C.Failed and then C.Value (2) = 2.0
        and then C.Value (3) = -3.0, "edge example");
      --  Given a bad input, when called, the error names it in Rust order.
      Bad (Load.Circular_Point (P, Clamped, 0.0, 1.0, 1.0), "a");
      Bad (Load.Circular_Point (P, Clamped, 1.0, NaN, 0.0), "p");
      Bad (Load.Circular_Point (P, Clamped, 1.0, 1.0, 0.0), "r");
      Bad (Load.Circular_Patch (P, Clamped, 1.0, 1.0, 2.0, 0.5), "c");
      Bad (Load.Circular_Patch (P, Clamped, 1.0, 1.0, 0.5, 2.0), "r");
      Assert (Shell.Cylinder_Edge (P, -1.0, NaN, 0.0, 0.0).Failure.Name
        (1 .. 6) = "radius", "radius first");
      Assert (Shell.Cylinder_Edge (P, 1.0, 0.0, 0.0, -1.0).Failed, "x");
   end Examples;

   procedure Run (Path : String) is
   begin
      Rows (Path, "circular_point", "clamped", 154);
      Rows (Path, "circular_point", "ss", 154);
      Rows (Path, "circular_patch", "clamped", 544);
      Rows (Path, "circular_patch", "ss", 544);
      Rows (Path, "cylinder_edge", "-", 436);
      Examples;
   end Run;
end Load_Cases;
