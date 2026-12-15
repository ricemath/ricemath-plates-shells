with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Annular;
with Ricemath_Plates_Shells.Circular;

procedure Test_Annular with SPARK_Mode => Off is --  Test float arithmetic.
   function Cast is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   generic
      type Real is digits <>;
   procedure Check (Path : String);
   procedure Check (Path : String) is
      package Plates is new Generic_Plate (Real);
      package Annular is new Ricemath_Plates_Shells.Annular (Real, Plates);
      package Circular is new Ricemath_Plates_Shells.Circular (Real, Plates);
      package Replay is new Fixtures.Replays (Real);
      use Annular;
      use type Fixtures.Number_Kind;
      NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
      Inf : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
      Pi : constant Real := Real (Long_Float'(3.141592653589793));
      P : constant Plates.Plate :=
        Plates.New_Plate (12.0, 1.0, Real (Long_Float'(0.3))).Value;
      Tol : constant Real := Real'Max (2.0e-12, 32.0 * Real'Model_Epsilon);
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
      begin
         if Plate.Failed then
            Got.Failure := Plate.Failure;
         else
            declare
               V : constant Annular_Result :=
                 (if R.Function_Name = "annular_uniform" then
                    Annular_Uniform (Plate.Value, Support, Arg (4), Arg (5), Arg (6), Arg (7))
                  else Annular_Inner_Load (Plate.Value, Support, Arg (4), Arg (5), Arg (6), Arg (7)));
            begin
               if V.Failed then
                  Got.Failure := V.Failure;
               else
                  Got.Length := 5;
                  Got.Data := Replay.Values (V.Value);
               end if;
            end;
         end if;
         return Got;
      end Evaluate;
      procedure Rows (Name, Method : String) is
         Stats : constant Replay.Report :=
           Replay.Replay (Path, Name, Method, Evaluate'Access);
      begin
         --  Given fixtures, when replayed, all values and error kinds/names pass.
         Assert (Stats.Rows = 484 and Stats.Error_Rows = 4
           and Stats.Failures = 0, Name & " replay " & Method);
      end Rows;
      procedure Edges (Support : Edge) is
         B : constant Real := Real (Long_Float'(0.3));
         U : constant Annular_Result := Annular_Uniform (P, Support, 1.0, B, 1.0, B);
         L : constant Annular_Result := Annular_Inner_Load (P, Support, 1.0, B, 1.0, B);
         UR : constant Annular_Result := Annular_Uniform (P, Support, 1.0, B, 1.0, 1.0);
         LR : constant Annular_Result := Annular_Inner_Load (P, Support, 1.0, B, 1.0, 1.0);
         Small : constant Annular_Result :=
           Annular_Uniform (P, Support, 1.0, 1.0e-4, 1.0, 0.5);
         Solid : constant Circular.Circular_Result :=
           Circular.Circular_Uniform (P, Support, 1.0, 1.0, 0.5);
      begin
         --  Given a free hole, when loaded, its radial moment is zero.
         Assert (abs U.Value (2) <= Tol and abs L.Value (2) <= Tol, "free moment");
         --  Given either load, when evaluated at the hole, shear balances force.
         Assert (U.Value (4) = 0.0
           and abs (L.Value (4) + 1.0 / (2.0 * Pi * B)) <= Tol, "hole shear");
         --  Given either support, when evaluated at the rim, its conditions hold.
         Assert (UR.Value (0) = 0.0 and LR.Value (0) = 0.0, "rim deflection");
         if Support = Clamped then
            Assert (abs UR.Value (1) <= Tol and abs LR.Value (1) <= Tol, "rim slope");
         else
            Assert (abs UR.Value (2) <= Tol and abs LR.Value (2) <= Tol, "rim moment");
         end if;
         --  Given a small hole, when loaded, deflection approaches a solid plate.
         Assert (abs ((Small.Value (0) - Solid.Value (0)) / Solid.Value (0)) <= 1.0e-5,
           "small hole limit");
      end Edges;
      procedure Bad (A, B, Load, R : Real; Name, Reason : String) is
         U : constant Annular_Result := Annular_Uniform (P, Clamped, A, B, Load, R);
         L : constant Annular_Result := Annular_Inner_Load (P, Simply_Supported, A, B, Load, R);
         Line_Name : constant String := (if Name = "q" then "p" else Name);
      begin
         --  Given bad inputs, when checked, first error and its text match Rust.
         Assert (U.Failed and then Message (U.Failure) =
           "invalid input " & Name & ": " & Reason, "uniform error order/text");
         Assert (L.Failed and then Message (L.Failure) =
           "invalid input " & Line_Name & ": " & Reason, "line error order/text");
      end Bad;
   begin
      Rows ("annular_uniform", "ss");
      Rows ("annular_uniform", "clamped");
      Rows ("annular_inner_load", "ss");
      Rows ("annular_inner_load", "clamped");
      for Support in Edge loop
         Edges (Support);
      end loop;
      Bad (0.0, NaN, NaN, NaN, "a", "must be finite and greater than 0");
      Bad (Inf, 0.3, 1.0, 0.5, "a", "must be finite and greater than 0");
      Bad (1.0, 1.0, 1.0, 1.0, "b", "must be finite and in (0, a)");
      Bad (1.0, 0.0, 1.0, 1.0, "b", "must be finite and in (0, a)");
      Bad (1.0, NaN, NaN, NaN, "b", "must be finite and in (0, a)");
      Bad (1.0, Inf, 1.0, 1.0, "b", "must be finite and in (0, a)");
      Bad (1.0, 0.3, NaN, NaN, "q", "must be finite");
      Bad (1.0, 0.3, Inf, 0.5, "q", "must be finite");
      Bad (1.0, 0.3, 1.0, 0.2, "r", "must be finite and in its stated range");
      Bad (1.0, 0.3, 1.0, 2.0, "r", "must be finite and in its stated range");
      Bad (1.0, 0.3, 1.0, NaN, "r", "must be finite and in its stated range");
      Bad (1.0, 0.3, 1.0, Inf, "r", "must be finite and in its stated range");
   end Check;
   procedure Check_F64 is new Check (Long_Float);
   procedure Check_F32 is new Check (Float);
begin
   Check_F64 ("tests/fixtures/cases.tsv");
   Check_F32 ("tests/fixtures/cases_f32.tsv");
end Test_Annular;
