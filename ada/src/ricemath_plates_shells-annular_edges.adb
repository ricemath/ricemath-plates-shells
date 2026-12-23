with Ricemath_Plates_Shells.Annular;
with Ricemath_Plates_Shells.Generic_Float;

package body Ricemath_Plates_Shells.Annular_Edges
  with SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   package Math is new Generic_Float (Long_Float);
   package Legacy is new Ricemath_Plates_Shells.Annular (Real, Plates);

   subtype LF is Long_Float;
   type Vec is array (Natural range 0 .. 3) of LF;
   type Pair is array (Natural range 0 .. 1) of LF;
   type Matrix is array (Natural range 0 .. 3, Natural range 0 .. 4) of LF;
   type Basis_Set is array (Natural range 0 .. 3) of Vec;

   Bad_Result : constant String := "the result is outside the finite range";

   function Basis (X, B : LF) return Basis_Set;
   function Check_Edges (Edges : Edge_Pair; A, B : Real) return Error;
   function Conditions (Kind : Annular_Edge; X, Nu : LF; V : Vec) return Pair;
   function Convert (V : Legacy.Annular_Result) return Edge_Result;
   function Evaluate
     (Plate    : Plates.Plate;
      Edges    : Edge_Pair;
      A, B, R  : LF;
      Ring     : Boolean;
      C, Scale : LF) return Edge_Result;
   function Fail (Name, Reason : String) return Edge_Result;
   function Legacy_Support
     (Edges : Edge_Pair; Support : out Edge) return Boolean;
   function Particular (X, B : LF; Ring : Boolean; C : LF) return Vec;
   function Pressure_Particular (X, B : LF) return Vec;
   function Range_Error (Name : String; V, Lo, Hi : Real) return Error;
   function Remainders (T : LF) return Vec;
   procedure Solve (M : in out Matrix; Ok : out Boolean; Sol : out Vec);

   function Annular_Ring
     (Plate : Plates.Plate; Edges : Edge_Pair; A, B, P, C, R : Real)
      return Edge_Result
   is
      E       : Error := Check_Edges (Edges, A, B);
      Support : Edge;
      Aa      : constant LF := LF (A);
   begin
      if E.Kind = Ok and then not P'Valid then
         E := Invalid ("p", "must be finite");
      end if;
      if E.Kind = Ok then
         E := Range_Error ("c", C, B, A);
      end if;
      if E.Kind = Ok then
         E := Range_Error ("r", R, B, A);
      end if;
      if E.Kind = Invalid_Input then
         return (True, E);
      end if;
      if C = B and then Legacy_Support (Edges, Support) then
         return
           Convert (Legacy.Annular_Inner_Load (Plate, Support, A, B, P, R));
      end if;
      return
        Evaluate
          (Plate,
           Edges,
           Aa,
           LF (B),
           LF (R),
           True,
           LF (C) / Aa,
           LF (P) / (2.0 * Math.Pi * LF (Plate.D)) * Aa * Aa);
   end Annular_Ring;

   function Annular_Uniform_Edges
     (Plate : Plates.Plate; Edges : Edge_Pair; A, B, Q, R : Real)
      return Edge_Result
   is
      E       : Error := Check_Edges (Edges, A, B);
      Support : Edge;
      Aa      : constant LF := LF (A);
   begin
      if E.Kind = Ok and then not Q'Valid then
         E := Invalid ("q", "must be finite");
      end if;
      if E.Kind = Ok then
         E := Range_Error ("r", R, B, A);
      end if;
      if E.Kind = Invalid_Input then
         return (True, E);
      end if;
      if Legacy_Support (Edges, Support) then
         return Convert (Legacy.Annular_Uniform (Plate, Support, A, B, Q, R));
      end if;
      return
        Evaluate
          (Plate,
           Edges,
           Aa,
           LF (B),
           LF (R),
           False,
           0.0,
           LF (Q) / LF (Plate.D) * Aa * Aa * Aa * Aa);
   end Annular_Uniform_Edges;

   function Basis (X, B : LF) return Basis_Set is
      Lg   : constant LF := Math.Ln_Ratio (X, B);
      Span : constant LF := -Math.Ln (B);
      Rem3 : constant Vec := Remainders (Lg);
      E    : constant LF := Math.Exp (2.0 * Lg);
      S2   : constant LF := Span * Span;
      S3   : constant LF := S2 * Span;
   begin
      return
        [[1.0, 0.0, 0.0, 0.0],
         [Lg / Span, 1.0 / (X * Span), -1.0 / (X * X * Span), 0.0],
         [Rem3 (0) / S2,
          2.0 * Math.Exp_M1 (2.0 * Lg) / (X * S2),
          (2.0 * E + 2.0) / (X * X * S2),
          0.0],
         [Rem3 (1) / S3,
          Rem3 (2) / (X * S3),
          (4.0 * Lg * E - Rem3 (2)) / (X * X * S3),
          4.0 / (B * B * X * S3)]];
   end Basis;

   function Check_Edges (Edges : Edge_Pair; A, B : Real) return Error is
   begin
      if not (for some E of Edges => E in Simply_Supported_Edge | Clamped_Edge)
      then
         return
           Invalid ("edges", "at least one edge must restrain deflection");
      end if;
      if not (A'Valid and then A > 0.0) then
         return Invalid ("a", "must be finite and greater than 0");
      end if;
      if not (B'Valid and then B > 0.0) then
         return Invalid ("b", "must be finite and greater than 0");
      end if;
      if B >= A then
         return Invalid ("b", "must be less than a");
      end if;
      --  A zero ratio makes ln(B/A) nonfinite.
      if LF (B) / LF (A) = 0.0 then
         return Invalid ("result", Bad_Result);
      end if;
      return (Kind => Ok);
   end Check_Edges;

   function Conditions (Kind : Annular_Edge; X, Nu : LF; V : Vec) return Pair
   is
      Moment : constant LF := V (2) + Nu * V (1) / X;
   begin
      case Kind is
         when Simply_Supported_Edge =>
            return [V (0), Moment];

         when Clamped_Edge          =>
            return [V (0), V (1)];

         when Guided_Edge           =>
            return [V (1), V (3)];

         when Free_Edge             =>
            return [Moment, V (3)];
      end case;
   end Conditions;

   function Convert (V : Legacy.Annular_Result) return Edge_Result
   is (if V.Failed then (True, V.Failure) else (False, Edge_Values (V.Value)));

   function Evaluate
     (Plate    : Plates.Plate;
      Edges    : Edge_Pair;
      A, B, R  : LF;
      Ring     : Boolean;
      C, Scale : LF) return Edge_Result
   is
      Nu    : constant LF := LF (Plate.Nu);
      Bn    : constant LF := B / A;
      M     : Matrix := [others => [others => 0.0]];
      X     : LF;
      Bas   : Basis_Set;
      Rhs   : Pair;
      Cond  : Pair;
      Ok    : Boolean;
      Coef  : Vec;
      Out_V : Vec;
      Bas_R : Basis_Set;
      Ms    : LF;
      Res   : Edge_Values;
      Rn    : constant LF := R / A;
   begin
      for K in 0 .. 1 loop
         X := (if K = 0 then Bn else 1.0);
         Bas := Basis (X, Bn);
         Rhs := Conditions (Edges (K + 1), X, Nu, Particular (X, Bn, Ring, C));
         if K = 0
           and then Ring
           and then C = X
           and then Edges (1) in Free_Edge | Guided_Edge
         then
            Rhs (1) := Rhs (1) - 1.0 / X;
         end if;
         for J in 0 .. 3 loop
            Cond := Conditions (Edges (K + 1), X, Nu, Bas (J));
            for I in 0 .. 1 loop
               M (2 * K + I, J) := Cond (I);
            end loop;
         end loop;
         for I in 0 .. 1 loop
            M (2 * K + I, 4) := -Rhs (I);
         end loop;
      end loop;
      Solve (M, Ok, Coef);
      if not Ok then
         return Fail ("result", "singular edge system");
      end if;
      Out_V := Particular (Rn, Bn, Ring, C);
      Bas_R := Basis (Rn, Bn);
      for J in 0 .. 3 loop
         for I in 0 .. 3 loop
            Out_V (I) := Out_V (I) + Coef (J) * Bas_R (J) (I);
         end loop;
      end loop;
      Ms := LF (Plate.D) * Scale / A / A;
      Res :=
        [Real (Scale * Out_V (0)),
         Real (Scale / A * Out_V (1)),
         Real (-Ms * (Out_V (2) + Nu * Out_V (1) / Rn)),
         Real (-Ms * (Out_V (1) / Rn + Nu * Out_V (2))),
         Real (-Ms / A * Out_V (3))];
      if (for all Item of Res => Item'Valid) then
         return (False, Res);
      end if;
      return Fail ("result", Bad_Result);
   end Evaluate;

   function Fail (Name, Reason : String) return Edge_Result
   is (True, Invalid (Name, Reason));

   function Legacy_Support
     (Edges : Edge_Pair; Support : out Edge) return Boolean is
   begin
      Support := Simply_Supported;
      if Edges (1) /= Free_Edge then
         return False;
      end if;
      case Edges (2) is
         when Simply_Supported_Edge =>
            return True;

         when Clamped_Edge          =>
            Support := Clamped;
            return True;

         when others                =>
            return False;
      end case;
   end Legacy_Support;

   function Particular (X, B : LF; Ring : Boolean; C : LF) return Vec is
      Lg     : LF;
      Rem3   : Vec;
      Factor : LF;
   begin
      if not Ring then
         return Pressure_Particular (X, B);
      elsif X < C then
         return [0.0, 0.0, 0.0, 0.0];
      end if;
      Lg := Math.Ln_Ratio (X, C);
      Rem3 := Remainders (Lg);
      Factor := C * C / 4.0;
      return
        [Factor * Rem3 (1),
         Factor * Rem3 (2) / X,
         Factor * (4.0 * Lg * Math.Exp (2.0 * Lg) - Rem3 (2)) / (X * X),
         1.0 / X];
   end Particular;

   function Pressure_Particular (X, B : LF) return Vec is
      T      : constant LF := Math.Ln_Ratio (X, B);
      B4     : constant LF := B * B * B * B;
      W      : LF := 0.0;
      First  : LF := 0.0;
      Second : LF := 0.0;
      P4     : LF := 1.0;
      P2     : LF := 1.0;
      Term   : LF;
      E2, E4 : LF;
   begin
      if T = 0.0 then
         return [0.0, 0.0, 0.0, 0.0];
      end if;
      if abs T <= 0.5 then
         for N in 1 .. 48 loop
            P4 := P4 * (4.0 * T / LF (N));
            P2 := P2 * (2.0 * T / LF (N));
            if N >= 4 then
               Term := (P4 + 4.0 * (1.0 - LF (N)) * P2) / 64.0;
               W := W + Term;
               First := First + LF (N) * Term / T;
               Second := Second + LF (N) * (LF (N) - 1.0) * Term / T / T;
            end if;
         end loop;
      else
         E2 := Math.Exp (2.0 * T);
         E4 := E2 * E2;
         W := (E4 + 4.0 * E2 - 5.0 - 4.0 * T - 8.0 * T * E2) / 64.0;
         First := (4.0 * E4 - 16.0 * T * E2 - 4.0) / 64.0;
         Second := (16.0 * E4 - 16.0 * E2 * (1.0 + 2.0 * T)) / 64.0;
      end if;
      return
        [B4 * W,
         B4 * First / X,
         B4 * (Second - First) / X / X,
         B * B * Math.Exp_M1 (2.0 * T) / (2.0 * X)];
   end Pressure_Particular;

   function Range_Error (Name : String; V, Lo, Hi : Real) return Error
   is (if V'Valid and then V >= Lo and then V <= Hi
       then (Kind => Ok)
       else Invalid (Name, "must be finite and in its stated range"));

   function Remainders (T : LF) return Vec is
      E      : LF;
      Power  : LF;
      Second : LF;
      Third  : LF := 0.0;
      Deriv  : LF := 0.0;
      Term   : LF;
   begin
      if abs T > 0.5 then
         E := Math.Exp (2.0 * T);
         return
           [Math.Exp_M1 (2.0 * T) - 2.0 * T,
            E * (T - 1.0) + T + 1.0,
            E * (2.0 * T - 1.0) + 1.0,
            0.0];
      end if;
      Power := 2.0 * T * T;
      Second := Power;
      for N in 3 .. 32 loop
         Power := Power * (2.0 * T / LF (N));
         Second := Second + Power;
         Third := Third + Power * (LF (N) / 2.0 - 1.0);
      end loop;
      Term := 2.0 * T * T;
      for N in 2 .. 32 loop
         Deriv := Deriv + Term * LF (N - 1);
         Term := Term * (2.0 * T / LF (N + 1));
      end loop;
      return [Second, Third, Deriv, 0.0];
   end Remainders;

   procedure Solve (M : in out Matrix; Ok : out Boolean; Sol : out Vec) is
      Pivot  : Natural;
      Value  : LF;
      Tmp    : LF;
      Factor : LF;
   begin
      Sol := [others => 0.0];
      for Col in 0 .. 3 loop
         Pivot := Col;
         for I in Col + 1 .. 3 loop
            if abs M (I, Col) >= abs M (Pivot, Col) then
               Pivot := I;
            end if;
         end loop;
         for J in 0 .. 4 loop
            Tmp := M (Col, J);
            M (Col, J) := M (Pivot, J);
            M (Pivot, J) := Tmp;
         end loop;
         Value := M (Col, Col);
         if Value = 0.0 or else not Value'Valid then
            Ok := False;
            return;
         end if;
         for J in 0 .. 4 loop
            M (Col, J) := M (Col, J) / Value;
         end loop;
         for I in 0 .. 3 loop
            if I /= Col then
               Factor := M (I, Col);
               for J in 0 .. 4 loop
                  M (I, J) := M (I, J) - Factor * M (Col, J);
               end loop;
            end if;
         end loop;
      end loop;
      for I in 0 .. 3 loop
         Sol (I) := M (I, 4);
      end loop;
      Ok := True;
   end Solve;

end Ricemath_Plates_Shells.Annular_Edges;
