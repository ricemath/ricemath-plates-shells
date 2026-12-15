with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Strings.Unbounded;  use Ada.Strings.Unbounded;
with AUnit.Assertions;       use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells.Membrane;
with Ricemath_Plates_Shells.Navier;

package body Membrane_Navier_Cases is
   function Cast is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   package Plates is new Generic_Plate (Real);
   package Math is new Ricemath_Plates_Shells.Generic_Float (Real);
   package M is new Ricemath_Plates_Shells.Membrane (Real, Math);
   package N is new Ricemath_Plates_Shells.Navier (Real, Plates, Math);
   package Replay is new Fixtures.Replays (Real);
   use type Fixtures.Number_Kind;
   NaN  : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
   Inf  : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
   Tol  : constant Real := Real'Max (1.0E-13, 32.0 * Real'Model_Epsilon);
   P    : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;
   Size : constant N.Pair := [1.0, 1.0];
   At_P : constant N.Pair := [0.2, 0.7];
   function Evaluate (R : Fixtures.Row) return Replay.Outcome is
      function A (I : Positive) return Real
      is (if R.Args (I).Kind = Fixtures.Finite
          then Real (R.Args (I).Value)
          elsif R.Args (I).Kind = Fixtures.Positive_Infinity
          then Inf
          elsif R.Args (I).Kind = Fixtures.Negative_Infinity
          then -Inf
          else NaN);
      function T (I : Positive) return N.Count
      is (N.Count (R.Args (I).Value));
      Name      : constant String := To_String (R.Function_Name);
      Got       : Replay.Outcome;
      V         : M.Membrane_Result;
      W         : N.Navier_Result;
      Is_Navier : constant Boolean :=
        Name'Length > 6
        and then Name (Name'First .. Name'First + 5) = "navier";
      Plate     : constant Plates.Plate_Result :=
        (if Is_Navier
         then Plates.New_Plate (A (1), A (2), A (3))
         else Plates.New_Plate (1.0, 1.0, 0.3));
   begin
      if Name = "sphere_pressure" then
         V := M.Sphere_Pressure (A (1), A (2));
      elsif Name = "cylinder_pressure" then
         V := M.Cylinder_Pressure (A (1), A (2));
      elsif Name = "cone_pressure" then
         V := M.Cone_Pressure (A (1), A (2), A (3));
      elsif Name = "ellipsoid_pressure" then
         V := M.Ellipsoid_Pressure (A (1), A (2), A (3), A (4));
      elsif Name = "torus_pressure" then
         V := M.Torus_Pressure (A (1), A (2), A (3), A (4));
      elsif Plate.Failed then
         Got.Failure := Plate.Failure;
         return Got;
      elsif Name = "navier_uniform" then
         W :=
           N.Navier_Uniform
             (Plate.Value, [A (4), A (5)], A (6), [A (7), A (8)], T (9));
      elsif Name = "navier_patch" then
         W :=
           N.Navier_Patch
             (Plate.Value,
              [A (4), A (5)],
              A (6),
              [A (7), A (8), A (9), A (10)],
              [A (11), A (12)],
              T (13));
      else
         W :=
           N.Navier_Point
             (Plate.Value,
              [A (4), A (5)],
              A (6),
              [A (7), A (8)],
              [A (9), A (10)],
              T (11));
      end if;
      if Is_Navier then
         Got.Length := 4;
         if W.Failed then
            Got.Failure := W.Failure;
         else
            for I in 0 .. 3 loop
               Got.Data (I) := W.Value (I);
            end loop;
         end if;
      else
         Got.Length := 2;
         if V.Failed then
            Got.Failure := V.Failure;
         else
            for I in 0 .. 1 loop
               Got.Data (I) := V.Value (I);
            end loop;
         end if;
      end if;
      return Got;
   end Evaluate;
   procedure Rows (Path, Name : String; Count, Errors : Natural) is
      S : constant Replay.Report :=
        Replay.Replay (Path, Name, "-", Evaluate'Access);
   begin
      --  Given each fixture row, when evaluated, its bound and error name pass.
      Assert
        (S.Rows = Count and S.Error_Rows = Errors and S.Failures = 0, Name);
   end Rows;
   function Name_Of (E : Error) return String
   is (E.Name (1 .. E.Name_Length));
   procedure Rust_Tests is
      S : constant M.Membrane_Result := M.Sphere_Pressure (5.0, 2.0);
      E : constant M.Membrane_Result :=
        M.Ellipsoid_Pressure (5.0, 2.0, 2.0, 0.7);
      U : constant N.Navier_Result :=
        N.Navier_Uniform (P, Size, 1.0, At_P, 25);
      V : constant N.Navier_Result :=
        N.Navier_Uniform (P, Size, 1.0, [0.7, 0.2], 25);
      X : constant N.Navier_Result :=
        N.Navier_Uniform (P, Size, 1.0, [0.0, 0.7], 25);
   begin
      --  Given a sphere-shaped ellipsoid, when loaded, the forces match.
      Assert
        (abs (E.Value (1) - S.Value (1)) <= Tol * abs S.Value (1),
         "sphere limit");
      --  Given a square plate, when loaded, symmetry and the edge hold.
      Assert (abs (U.Value (0) - V.Value (0)) <= Tol, "symmetry");
      Assert (abs X.Value (0) <= Tol * 1.0E-3, "edge");
      --  Given invalid inputs, when called, the first Rust field fails.
      Assert (Name_Of (M.Sphere_Pressure (NaN, 0.0).Failure) = "p", "p");
      Assert
        (Name_Of (M.Torus_Pressure (1.0, 1.0, 0.5, 0.0).Failure) = "r0", "r0");
      Assert
        (Name_Of (M.Sphere_Pressure (Real'Last, 2.0).Failure) = "result",
         "result");
      Assert
        (Name_Of (N.Navier_Uniform (P, Size, 1.0, At_P, 0).Failure) = "terms",
         "terms");
      Assert
        (Name_Of
           (N.Navier_Patch (P, Size, 1.0, [0.0, 0.5, 1.0, 1.0], At_P, 1)
              .Failure)
         = "patch",
         "patch");
      Assert
        (Name_Of (N.Navier_Point (P, Size, 1.0, [1.1, 0.5], At_P, 1).Failure)
         = "load",
         "load");
   end Rust_Tests;
   procedure Run (Path : String) is
   begin
      Rows (Path, "sphere_pressure", 15, 3);
      Rows (Path, "cylinder_pressure", 14, 2);
      Rows (Path, "cone_pressure", 20, 4);
      Rows (Path, "ellipsoid_pressure", 100, 4);
      Rows (Path, "torus_pressure", 45, 5);
      Rows (Path, "navier_uniform", 100, 4);
      Rows (Path, "navier_patch", 197, 5);
      Rows (Path, "navier_point", 197, 5);
      Rust_Tests;
   end Run;
end Membrane_Navier_Cases;
