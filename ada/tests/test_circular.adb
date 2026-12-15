with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures;
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Circular;

procedure Test_Circular with SPARK_Mode => Off is --  Test float arithmetic.
   function Cast is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   generic
      type Real is digits <>;
   procedure Check (Path : String);
   procedure Check (Path : String) is
      package Plates is new Generic_Plate (Real);
      package Circular is new Ricemath_Plates_Shells.Circular (Real, Plates);
      package Replay is new Fixtures.Replays (Real);
      use Circular;
      use type Fixtures.Number_Kind;
      NaN : constant Real := Real (Cast (16#7ff8_0000_0000_0000#));
      Inf : constant Real := Real (Cast (16#7ff0_0000_0000_0000#));
      P : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.0).Value;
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
               V : constant Circular_Result :=
                 Circular_Uniform (Plate.Value, Support, Arg (4), Arg (5), Arg (6));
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
      procedure Rows (Method : String) is
         Stats : constant Replay.Report :=
           Replay.Replay (Path, "circular_uniform", Method, Evaluate'Access);
      begin
         --  Given fixtures, replay checks every value and error name and kind.
         Assert (Stats.Rows = 230 and Stats.Error_Rows = 5
           and Stats.Failures = 0, "circular replay " & Method);
      end Rows;
      procedure Bad (A, Q, R : Real; Name, Reason : String) is
         V : constant Circular_Result := Circular_Uniform (P, Clamped, A, Q, R);
      begin
         Assert (V.Failed and then Message (V.Failure) =
           "invalid input " & Name & ": " & Reason, "error order and text");
      end Bad;
      procedure Properties is
         type Samples is array (Positive range <>) of Real;
         C : constant Circular_Result := Circular_Uniform (P, Clamped, 2.0, 64.0, 0.0);
         S : constant Circular_Result :=
           Circular_Uniform (P, Simply_Supported, 2.0, 64.0, 0.0);
      begin
         --  Given D=1, centre deflections reproduce the Rust unit test.
         Assert (not C.Failed and then C.Value (0) = 16.0, "clamped centre");
         Assert (not S.Failed and then S.Value (0) = 80.0, "supported centre");
         for Nu of Samples'[0.0, Real (Long_Float'(0.3)), Real (Long_Float'(0.49))] loop
            declare
               Plate : constant Plates.Plate :=
                 Plates.New_Plate (2.0e11, 0.01, Nu).Value;
               SC : constant Circular_Result :=
                 Circular_Uniform (Plate, Simply_Supported, 0.4, 5.0e3, 0.0);
               CC : constant Circular_Result :=
                 Circular_Uniform (Plate, Clamped, 0.4, 5.0e3, 0.0);
               SE : constant Circular_Result :=
                 Circular_Uniform (Plate, Simply_Supported, 0.4, 5.0e3, 0.4);
               CE : constant Circular_Result :=
                 Circular_Uniform (Plate, Clamped, 0.4, 5.0e3, 0.4);
            begin
               --  Given either support, the centre ratio and edge conditions hold.
               Assert (abs (SC.Value (0) / CC.Value (0)
                 - (5.0 + Nu) / (1.0 + Nu)) < 16.0 * Real'Model_Epsilon,
                 "centre ratio");
               Assert (SE.Value (0) = 0.0 and SE.Value (2) = 0.0
                 and CE.Value (0) = 0.0 and CE.Value (1) = 0.0, "edge conditions");
            end;
         end loop;
         for R of Samples'[Real (Long_Float'(0.05)), Real (Long_Float'(0.2)),
                            Real (Long_Float'(0.3))] loop
            declare
               Plate : constant Plates.Plate := Plates.New_Plate (70.0e9, 0.003, 0.33).Value;
               V : constant Circular_Result :=
                 Circular_Uniform (Plate, Clamped, 0.3, 1200.0, R);
               Pi : constant Real := Real (Long_Float'(3.141592653589793));
            begin
               --  Given radius R, rim shear balances the load on its disk.
               Assert (abs (2.0 * Pi * R * V.Value (4) + 1200.0 * Pi * R * R)
                 < 1.0e-3, "shear from statics");
            end;
         end loop;
      end Properties;
      procedure Near_Edge_And_Loads is
         Radius : constant Long_Float := 1.0 - 1.0 / 1_048_576.0;
         Delta_Sq : constant Long_Float := (1.0 - Radius) * (1.0 + Radius);
      begin
         for Support in Edge loop
            declare
               V : constant Circular_Result :=
                 Circular_Uniform (P, Support, 1.0, 1.0, Real (Radius));
               At_Edge : constant Circular_Result :=
                 Circular_Uniform (P, Support, 1.0, 1.0, 1.0);
               Expected : constant Long_Float :=
                 (if Support = Clamped then Delta_Sq * Delta_Sq / 64.0
                  else Delta_Sq * (4.0 + Delta_Sq) / 64.0);
               Positive_Load : constant Circular_Result :=
                 Circular_Uniform (P, Support, 2.0, 64.0, 1.0);
               Negative_Load : constant Circular_Result :=
                 Circular_Uniform (P, Support, 2.0, -64.0, 1.0);
               Zero_Load : constant Circular_Result :=
                 Circular_Uniform (P, Support, 2.0, 0.0, 1.0);
            begin
               --  Given a radius near A, when evaluated, deflection stays accurate.
               Assert (not V.Failed and then
                 abs (Long_Float (V.Value (0)) - Expected)
                   <= 64.0 * Long_Float (Real'Model_Epsilon) * Expected,
                 "near-edge deflection");
               --  Given the edge, when evaluated, its support conditions hold.
               Assert (not At_Edge.Failed and then At_Edge.Value (0) = 0.0
                 and then (if Support = Clamped then At_Edge.Value (1) = 0.0
                           else At_Edge.Value (2) = 0.0), "exact edge");
               --  Given signed loads, when evaluated, all outputs scale linearly.
               Assert (not Positive_Load.Failed and not Negative_Load.Failed
                 and not Zero_Load.Failed, "finite signed loads");
               for I in Circular_Values'Range loop
                  Assert (Negative_Load.Value (I) = -Positive_Load.Value (I)
                    and Zero_Load.Value (I) = 0.0, "load linearity");
               end loop;
            end;
         end loop;
      end Near_Edge_And_Loads;
      procedure Overflow is
         Large_Radius : constant Real :=
           (if Real'Machine_Emax = Float'Machine_Emax
            then Real (Long_Float'(3.0e10)) else Real (Long_Float'(1.0e160)));
      begin
         for Support in Edge loop
            declare
               V : constant Circular_Result :=
                 Circular_Uniform (P, Support, Large_Radius, 1.0, 0.0);
            begin
               --  Given finite inputs that overflow, return the Rust error value.
               Assert (V.Failed and then Message (V.Failure) =
                 "invalid input a: the result is outside the finite range",
                 "overflow in either support");
            end;
         end loop;
      end Overflow;
   begin
      Rows ("ss");
      Rows ("clamped");
      Properties;
      Near_Edge_And_Loads;
      Overflow;
      --  Given bad inputs, the first bad argument has the Rust error text.
      Bad (0.0, NaN, -1.0, "a", "must be finite and greater than 0");
      Bad (-Inf, NaN, -1.0, "a", "must be finite and greater than 0");
      Bad (Inf, 1.0, 0.0, "a", "must be finite and greater than 0");
      Bad (NaN, 1.0, 0.0, "a", "must be finite and greater than 0");
      Bad (1.0, NaN, -1.0, "q", "must be finite");
      Bad (1.0, -Inf, NaN, "q", "must be finite");
      Bad (1.0, Inf, 0.0, "q", "must be finite");
      Bad (1.0, 1.0, 1.5, "r", "must be finite and in its stated range");
      Bad (1.0, 1.0, -1.0, "r", "must be finite and in its stated range");
      Bad (1.0, 1.0, NaN, "r", "must be finite and in its stated range");
      Bad (1.0, 1.0, -Inf, "r", "must be finite and in its stated range");
      Bad (1.0, 1.0, Inf, "r", "must be finite and in its stated range");
      Bad (Real'Last, Real'Last, 0.0, "a", "the result is outside the finite range");
   end Check;
   procedure Single is new Check (Float);
   procedure Double is new Check (Long_Float);
begin
   Single ("tests/fixtures/cases_f32.tsv");
   Double ("tests/fixtures/cases.tsv");
end Test_Circular;
