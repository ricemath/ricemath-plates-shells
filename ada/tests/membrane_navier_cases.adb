with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells.Membrane;
with Ricemath_Plates_Shells.Navier;
package body Membrane_Navier_Cases is
   function Cast is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   package Plates is new Generic_Plate (Real);
   package Math is new Ricemath_Plates_Shells.Generic_Float (Real);
   package M is new Ricemath_Plates_Shells.Membrane (Real, Math);
   package N is new Ricemath_Plates_Shells.Navier (Real, Plates, Math);
   package Replay is new Fixtures.Replays (Real);
   use type Fixtures.Number_Kind;
   use type M.Membrane_Values;
   NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
   Inf : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
   Tol : constant Real := Real'Max (1.0E-13, 32.0 * Real'Model_Epsilon);
   P   : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;
   Size : constant N.Pair := [1.0, 1.0];
   At_P : constant N.Pair := [0.2, 0.7];
   function Evaluate (R : Fixtures.Row) return Replay.Outcome is
      function A (I : Positive) return Real is
        (if R.Args (I).Kind = Fixtures.Finite then Real (R.Args (I).Value)
         elsif R.Args (I).Kind = Fixtures.Positive_Infinity then Inf
         elsif R.Args (I).Kind = Fixtures.Negative_Infinity then -Inf
         else NaN);
      function T (I : Positive) return N.Count
      is (N.Count (R.Args (I).Value));
      Name : constant String := To_String (R.Function_Name);
      Got  : Replay.Outcome;
      V    : M.Membrane_Result;
      W    : N.Navier_Result;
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
      else
         declare
            Plate : constant Plates.Plate_Result :=
              Plates.New_Plate (A (1), A (2), A (3));
         begin
         if Plate.Failed then
            Got.Failure := Plate.Failure;
            return Got;
         end if;
         if Name = "navier_uniform" then
            W := N.Navier_Uniform
              (Plate.Value, [A (4), A (5)], A (6), [A (7), A (8)], T (9));
         elsif Name = "navier_patch" then
            W := N.Navier_Patch
              (Plate.Value, [A (4), A (5)], A (6),
               [A (7), A (8), A (9), A (10)], [A (11), A (12)], T (13));
         else
            W := N.Navier_Point
              (Plate.Value, [A (4), A (5)], A (6), [A (7), A (8)],
               [A (9), A (10)], T (11));
         end if;
         if W.Failed then
            Got.Failure := W.Failure;
         else
            Got.Length := 4;
            for I in 0 .. 3 loop
               Got.Data (I) := W.Value (I);
            end loop;
         end if;
         return Got;
         end;
      end if;
      if V.Failed then
         Got.Failure := V.Failure;
      else
         Got.Length := 2;
         for I in 0 .. 1 loop
            Got.Data (I) := V.Value (I);
         end loop;
      end if;
      return Got;
   end Evaluate;
   procedure Rows (Path, Name : String; Count, Errors : Natural) is
      S : constant Replay.Report :=
        Replay.Replay (Path, Name, "-", Evaluate'Access);
   begin
      --  Given each fixture row, when evaluated, its bound and error name pass.
      Assert (S.Rows = Count and S.Error_Rows = Errors and S.Failures = 0, Name);
   end Rows;
   procedure Bad (V : M.Membrane_Result; Name : String) is
   begin
      Assert (V.Failed and then V.Failure.Name (1 .. V.Failure.Name_Length) = Name, Name);
   end Bad;
   procedure Bad (V : N.Navier_Result; Name : String) is
   begin
      Assert (V.Failed and then V.Failure.Name (1 .. V.Failure.Name_Length) = Name, Name);
   end Bad;
   procedure Membrane_Properties is
      type List is array (Positive range <>) of Real;
      E, S, C : M.Membrane_Result;
      T       : M.Membrane_Result;
   begin
      --  Given a sphere-shaped ellipsoid and a zero-angle cone, results match.
      for Pr of List'[-7.0, 0.0, 5.0] loop
         S := M.Sphere_Pressure (Pr, 2.0);
         for Phi of List'[0.0, 0.7, 1.5] loop
            E := M.Ellipsoid_Pressure (Pr, 2.0, 2.0, Phi);
            for I in 0 .. 1 loop
               Assert (abs (E.Value (I) - S.Value (I)) <= Tol * abs S.Value (I), "sphere limit");
            end loop;
         end loop;
         C := M.Cone_Pressure (Pr, 0.0, 2.0);
         T := M.Cylinder_Pressure (Pr, 2.0);
         Assert (C.Value = T.Value, "cone is cylinder");
         for Phi of List'[-1.0, 0.0, 2.0] loop
            T := M.Torus_Pressure (Pr, 1.0, 3.0, Phi);
            Assert (T.Value (1) = Pr / 2.0, "torus hoop");
         end loop;
      end loop;
      --  Given an ellipsoid, when loaded, Laplace equilibrium holds.
      for Pr of List'[-7.0, 5.0] loop
         for Phi of List'[0.3, 1.0, 1.5] loop
            declare
               Gg : constant Real := Math.Hypot (2.0 * Math.Sin (Phi), Math.Cos (Phi));
               R1 : constant Real := 4.0 / (Gg * Gg * Gg);
               R2 : constant Real := 4.0 / Gg;
            begin
               E := M.Ellipsoid_Pressure (Pr, 2.0, 1.0, Phi);
               Assert (abs (E.Value (0) / R1 + E.Value (1) / R2 - Pr) <= Tol * abs Pr, "laplace");
            end;
         end loop;
      end loop;
   end Membrane_Properties;
   procedure Membrane_Errors is
   begin
      --  Given invalid inputs, when called, the first Rust field fails.
      Bad (M.Sphere_Pressure (1.0, 0.0), "radius");
      Bad (M.Cylinder_Pressure (1.0, 0.0), "radius");
      Bad (M.Cone_Pressure (1.0, Math.Pi * 0.5, 1.0), "alpha");
      Bad (M.Torus_Pressure (1.0, 1.0, 1.0, 0.0), "r0");
      Bad (M.Torus_Pressure (1.0, 1.0, 0.5, 0.0), "r0");
      Bad (M.Sphere_Pressure (NaN, 0.0), "p");
      Bad (M.Cylinder_Pressure (Inf, 0.0), "p");
      Bad (M.Cone_Pressure (NaN, -1.0, 0.0), "p");
      Bad (M.Cone_Pressure (1.0, -1.0, 0.0), "alpha");
      Bad (M.Cone_Pressure (1.0, 0.0, 0.0), "r0");
      Bad (M.Ellipsoid_Pressure (NaN, 0.0, 0.0, -1.0), "p");
      Bad (M.Ellipsoid_Pressure (1.0, 0.0, 0.0, -1.0), "a");
      Bad (M.Ellipsoid_Pressure (1.0, 1.0, 0.0, -1.0), "b");
      Bad (M.Ellipsoid_Pressure (1.0, 1.0, 1.0, -1.0), "phi");
      Bad (M.Ellipsoid_Pressure (1.0, 1.0, 1.0, Math.Pi + 0.1), "phi");
      Bad (M.Torus_Pressure (NaN, 0.0, 0.0, NaN), "p");
      Bad (M.Torus_Pressure (1.0, 0.0, 0.0, NaN), "a");
      Bad (M.Torus_Pressure (1.0, 1.0, 1.0, NaN), "r0");
      Bad (M.Torus_Pressure (1.0, 1.0, 2.0, NaN), "phi");
      Bad (M.Sphere_Pressure (Real'Last, 2.0), "result");
   end Membrane_Errors;
   procedure Navier_Tests is
      U, V, X : N.Navier_Result;
      Nan4 : constant N.Quad := [others => NaN];
      Nan2 : constant N.Pair := [others => NaN];
      Ok4  : constant N.Quad := [0.5, 0.5, 1.0, 1.0];
      type Pts_T is array (1 .. 3) of N.Pair;
      Pts  : constant Pts_T := [[0.4, 2.1], [1.0, 1.5], [0.0, 0.9]];
   begin
      --  Given a square plate, when loaded, symmetry and the edge hold.
      U := N.Navier_Uniform (P, Size, 1.0, At_P, 25);
      V := N.Navier_Uniform (P, Size, 1.0, [0.7, 0.2], 25);
      X := N.Navier_Uniform (P, Size, 1.0, [0.0, 0.7], 25);
      Assert (abs (U.Value (0) - V.Value (0)) <= Tol and abs (U.Value (1) - V.Value (2)) <= Tol, "symmetry");
      Assert (abs X.Value (0) <= Tol * 1.0E-3 and abs X.Value (1) <= Tol * 1.0E-3, "edge");
      --  Given a patch of the whole plate, when solved, it equals uniform.
      for K in 1 .. 3 loop
         declare
            Pt : constant N.Pair := Pts (K);
         begin
         U := N.Navier_Uniform (P, [2.0, 3.0], 1.0, Pt, 11);
         V := N.Navier_Patch (P, [2.0, 3.0], 1.0, [1.0, 1.5, 2.0, 3.0], Pt, 11);
         for I in 0 .. 3 loop
            Assert (abs (U.Value (I) - V.Value (I)) <= Tol * abs U.Value (I) + Tol * 1.0E-3, "patch");
         end loop;
         end;
      end loop;
      --  Given invalid inputs, when called, the first Rust field fails.
      Bad (N.Navier_Uniform (P, Size, 1.0, At_P, 0), "terms");
      Bad (N.Navier_Patch (P, Size, 1.0, Ok4, At_P, 0), "terms");
      Bad (N.Navier_Point (P, Size, 1.0, At_P, At_P, 0), "terms");
      Bad (N.Navier_Patch (P, Size, 1.0, [0.0, 0.5, 1.0, 1.0], At_P, 1), "patch");
      Bad (N.Navier_Point (P, Size, 1.0, [1.1, 0.5], At_P, 1), "load");
      Bad (N.Navier_Uniform (P, Size, 1.0, [0.5, 1.1], 1), "at");
      Bad (N.Navier_Uniform (P, [0.0, 1.0], NaN, At_P, 0), "size");
      Bad (N.Navier_Patch (P, Size, NaN, Nan4, At_P, 0), "q");
      Bad (N.Navier_Point (P, Size, NaN, Nan2, At_P, 0), "p");
      Bad (N.Navier_Patch (P, Size, 1.0, Nan4, Nan2, 0), "patch");
      Bad (N.Navier_Point (P, Size, 1.0, [Inf, Inf], Nan2, 0), "load");
      Bad (N.Navier_Uniform (P, Size, 1.0, Nan2, 0), "at");
      Bad (N.Navier_Uniform (P, Size, Real'Last, At_P, 1), "result");
   end Navier_Tests;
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
      Membrane_Properties;
      Membrane_Errors;
      Navier_Tests;
   end Run;
end Membrane_Navier_Cases;
