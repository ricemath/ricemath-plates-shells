with Ada.Unchecked_Conversion; with Ada.Strings.Unbounded; use Ada.Strings.Unbounded; with Interfaces;
with AUnit.Assertions; use AUnit.Assertions; with Fixtures; with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Generic_Float; with Ricemath_Plates_Shells.Dome; with Ricemath_Plates_Shells.Levy;
package body Dome_Levy_Cases is
   function Cast is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   package Plates is new Generic_Plate (Real);
   package Math is new Ricemath_Plates_Shells.Generic_Float (Real);
   package D is new Ricemath_Plates_Shells.Dome (Real, Math);
   package L is new Ricemath_Plates_Shells.Levy (Real, Plates, Math);
   package Replay is new Fixtures.Replays (Real); use type Fixtures.Number_Kind;
   NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
   Inf : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
   P : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value; type List is array (Positive range <>) of Real;
   use type D.Dome_Values; use type L.Levy_Values; Tol : constant Real := Real'Max (1.0E-13, 32.0 * Real'Model_Epsilon);
   function Evaluate (R : Fixtures.Row) return Replay.Outcome is
      function A (I : Positive) return Real is
        (if R.Args (I).Kind = Fixtures.Finite then Real (R.Args (I).Value)
         elsif R.Args (I).Kind = Fixtures.Positive_Infinity then Inf
         elsif R.Args (I).Kind = Fixtures.Negative_Infinity then -Inf else NaN); Got : Replay.Outcome; V : D.Dome_Result;
      W : L.Levy_Result; begin
      if R.Function_Name = "spherical_dome_weight" then
         V := D.Spherical_Dome_Weight (A (1), A (2), A (3));
      elsif R.Function_Name = "spherical_dome_snow" then
         V := D.Spherical_Dome_Snow (A (1), A (2), A (3));
      elsif R.Function_Name = "conical_roof_weight" then
         V := D.Conical_Roof_Weight (A (1), A (2), A (3));
      else
         declare
            Plate : constant Plates.Plate_Result := Plates.New_Plate (A (1), A (2), A (3)); begin
            if Plate.Failed then
               Got.Failure := Plate.Failure; return Got; end if;
            if R.Function_Name = "levy_clamped" then
               W := L.Levy_Clamped (Plate.Value, [A (4), A (5)], A (6), [A (7), A (8)],
                                    Interfaces.Unsigned_32 (A (9)));
      else
               W := L.Levy_Simply_Supported (Plate.Value, [A (4), A (5)], A (6),
                        [A (7), A (8)], Interfaces.Unsigned_32 (A (9))); end if;
         end;
         if W.Failed then Got.Failure := W.Failure;
      else
            Got.Length := 4; for I in 0 .. 3 loop Got.Data (I) := W.Value (I); end loop; end if; return Got; end if;
      if V.Failed then Got.Failure := V.Failure;
      else
         Got.Length := 2; for I in 0 .. 1 loop Got.Data (I) := V.Value (I); end loop; end if; return Got;
   end Evaluate;
   procedure Rows (Path, Name : String; Count : Natural) is
      S : constant Replay.Report := Replay.Replay (Path, Name, "-", Evaluate'Access); begin
      --  Given each fixture row, when evaluated, its bound and error name pass.
      Assert (S.Rows = Count and S.Error_Rows = 4 and S.Failures = 0, Name);
   end Rows;
   procedure Bad (V : D.Dome_Result; Name : String) is
   begin Assert (V.Failed and then V.Failure.Name (1 .. V.Failure.Name_Length) = Name, Name);
   end Bad;
   function Solve (Size : L.Pair; Q : Real; At_Point : L.Pair;
                   Terms : Interfaces.Unsigned_32; E : Edge) return L.Levy_Result is
     (if E = Clamped then L.Levy_Clamped (P, Size, Q, At_Point, Terms)
      else L.Levy_Simply_Supported (P, Size, Q, At_Point, Terms));
   procedure Properties is
      V, W : D.Dome_Result; A, B : L.Levy_Result; begin
      --  Given spherical caps, when loaded, vertical and normal equilibrium hold.
      for Phi of List'[0.2, 1.0, 2.0] loop
         V := D.Spherical_Dome_Weight (2.0, 5.0, Phi);
         Assert (abs (-Math.Sin (Phi)**2 * V.Value (0) - 10.0 * (1.0 - Math.Cos (Phi)))
                 <= Tol * 20.0, "cap equilibrium"); end loop; for Phi of List'[0.0, 0.5, 1.2] loop
         V := D.Spherical_Dome_Snow (2.0, 5.0, Phi);
         Assert (abs ((V.Value (0) + V.Value (1)) / 5.0 + 2.0 * Math.Cos (Phi)**2)
                 <= Tol * 2.0, "snow equilibrium"); W := D.Conical_Roof_Weight (2.0, Phi, 0.0);
         Assert (W.Value = D.Dome_Values'(0.0, 0.0), "apex"); end loop; V := D.Spherical_Dome_Weight (2.0, 5.0, 0.85);
      W := D.Spherical_Dome_Weight (2.0, 5.0, 0.95); Assert (V.Value (1) < 0.0 and W.Value (1) > 0.0, "hoop sign");
      Bad (D.Spherical_Dome_Weight (2.0, 5.0, Math.Pi), "phi"); Bad (D.Spherical_Dome_Snow (2.0, 5.0, 1.6), "phi");
      Bad (D.Conical_Roof_Weight (2.0, Math.Pi * 0.5, 1.0), "alpha"); Bad (D.Conical_Roof_Weight (2.0, 0.5, -1.0), "s");
      V := D.Spherical_Dome_Snow (2.0, 5.0, Math.Pi * 0.5); W := D.Conical_Roof_Weight (2.0, 0.0, 3.0);
      Assert (abs (V.Value (0) + V.Value (1)) <= Tol and W.Value (0) = -3.0
              and W.Value (1) = 0.0, "included endpoints"); for E in Edge loop
         A := Solve ([2.0, 3.0], 1.0, [0.6, 0.4], 41, E); B := Solve ([2.0, 3.0], 1.0, [0.6, -0.4], 41, E);
         Assert (A.Value (0 .. 2) = B.Value (0 .. 2)
                 and A.Value (3) = -B.Value (3), "reflection"); for X of List'[0.0, 0.6, 1.0, 2.0] loop
            for Y of List'[-1.5, 1.5] loop
               A := Solve ([2.0, 3.0], 1.0, [X, Y], 41, E); Assert (abs A.Value (0) <= Tol * 16.0 / P.D, "edge"); end loop;
         end loop; A := Solve ([1.0, 20.0], 1.0, [0.5, 0.0], 201, E); Assert (abs (A.Value (0) / (5.0 / (384.0 * P.D)) - 1.0)
                 <= Real'Max (1.0E-6, Tol), "strip"); end loop;
   end Properties;
   procedure Inputs is
      W : L.Levy_Result;
      procedure Bad_Levy (Size : L.Pair; Q : Real; At_Point : L.Pair;
                          Terms : Interfaces.Unsigned_32; E : Edge; Name : String) is
      begin W := Solve (Size, Q, At_Point, Terms, E);
         Assert (W.Failed and then W.Failure.Name (1 .. W.Failure.Name_Length) = Name, Name);
      end Bad_Levy; begin
      --  Given invalid inputs, when called, the first Rust field fails.
      for V of List'[NaN, Inf, -Inf] loop
         Bad (D.Spherical_Dome_Weight (V, 0.0, -1.0), "g"); Bad (D.Spherical_Dome_Snow (V, 0.0, -1.0), "s");
         Bad (D.Conical_Roof_Weight (V, -1.0, -1.0), "g"); Bad (D.Spherical_Dome_Weight (2.0, V, -1.0), "radius");
         Bad (D.Spherical_Dome_Snow (2.0, V, -1.0), "radius"); Bad (D.Spherical_Dome_Weight (2.0, 5.0, V), "phi");
         Bad (D.Spherical_Dome_Snow (2.0, 5.0, V), "phi"); Bad (D.Conical_Roof_Weight (2.0, V, -1.0), "alpha");
         Bad (D.Conical_Roof_Weight (2.0, 0.5, V), "s"); end loop; for V of List'[0.0, -1.0] loop
         Bad (D.Spherical_Dome_Weight (2.0, V, -1.0), "radius"); Bad (D.Spherical_Dome_Snow (2.0, V, -1.0), "radius");
      end loop; Bad (D.Spherical_Dome_Weight (2.0, 5.0, -0.1), "phi"); Bad (D.Spherical_Dome_Snow (2.0, 5.0, -0.1), "phi");
      Bad (D.Conical_Roof_Weight (2.0, -0.1, -1.0), "alpha"); for E in Edge loop
         Bad_Levy ([2.0, 3.0], 1.0, [0.6, 0.4], 0, E, "terms"); Bad_Levy ([2.0, 3.0], 1.0, [0.6, 1.6], 41, E, "at");
         Bad_Levy ([0.0, 3.0], 1.0, [0.0, 0.0], 41, E, "size"); Bad_Levy ([2.0, 0.0], 1.0, [0.0, 0.0], 41, E, "size");
         Bad_Levy ([NaN, 3.0], NaN, [NaN, 0.0], 0, E, "size"); Bad_Levy ([2.0, Inf], 1.0, [0.0, 0.0], 41, E, "size");
         Bad_Levy ([2.0, 3.0], NaN, [NaN, 0.0], 0, E, "q"); Bad_Levy ([2.0, 3.0], Inf, [0.0, 0.0], 41, E, "q");
         Bad_Levy ([2.0, 3.0], 1.0, [NaN, 0.0], 0, E, "at"); Bad_Levy ([2.0, 3.0], 1.0, [0.0, NaN], 41, E, "at");
         for X of List'[-0.1, 2.1] loop
            Bad_Levy ([2.0, 3.0], 1.0, [X, 0.0], 41, E, "at"); end loop;
         Bad_Levy ([2.0, 3.0], 1.0, [0.0, -1.6], 41, E, "at"); end loop;
   end Inputs;
   procedure Result_Range is
      V : D.Dome_Result;
      W : L.Levy_Result;
   begin
      --  Given finite loads that overflow, calls return the Rust result error.
      V := D.Spherical_Dome_Weight (Real'Last, 2.0, 0.0);
      Bad (V, "result");
      Assert (Message (V.Failure) =
        "invalid input result: the result is outside the finite range", "result text");
      Bad (D.Spherical_Dome_Snow (Real'Last, 2.0, 0.0), "result");
      Bad (D.Conical_Roof_Weight (Real'Last, 0.0, 2.0), "result");
      for E in Edge loop
         W := Solve ([2.0, 3.0], Real'Last, [0.6, 0.4], 1, E);
         Assert (W.Failed and then Message (W.Failure) =
           "invalid input result: the result is outside the finite range", "Levy overflow");
      end loop;
   end Result_Range;
   procedure Run (Path : String) is
   begin Rows (Path, "spherical_dome_weight", 52); Rows (Path, "spherical_dome_snow", 44);
      Rows (Path, "conical_roof_weight", 52); Rows (Path, "levy_simply_supported", 244); Rows (Path, "levy_clamped", 244);
      Properties; Inputs; Result_Range;
   end Run;
end Dome_Levy_Cases;
