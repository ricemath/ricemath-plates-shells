with Ricemath_Plates_Shells.Generic_Float;

package body Ricemath_Plates_Shells.Levy_Edges
  with SPARK_Mode => Off  --  The series use floating point arithmetic.
is
   package Math is new Generic_Float (Real);

   type Vec4 is array (Natural range 0 .. 3) of Real;
   type Basis_Set is array (Natural range 0 .. 3) of Vec4;
   type Matrix is array (Natural range <>, Natural range <>) of Real;
   type Vector is array (Natural range <>) of Real;

   Bad_Result : constant String := "the result is outside the finite range";

   procedure Accumulate
     (Acc : in out Vec4; Nu : Real; Y : Vec4; Wfac, Mfac, Lx : Real);
   function Basis (U, U0, U1 : Real) return Basis_Set;
   function Check_At (Size, At_Point : Pair; Terms : Natural) return Error;
   function Check_Size (Size : Pair) return Error;
   function Cond
     (Kind : Levy_Edge; I : Natural; D : Vec4; Nu : Real) return Real;
   procedure Edge_Rows
     (A          : in out Matrix;
      B          : in out Vector;
      Row0, Col0 : Natural;
      Kind       : Levy_Edge;
      Bas        : Basis_Set;
      Particular : Vec4;
      Nu         : Real);
   function Eval
     (C : Vector; First : Natural; Bas : Basis_Set; Particular : Vec4)
      return Vec4;
   function Finish (V : Vec4) return Levy_Result;
   procedure Gauss
     (A : in out Matrix; B : in out Vector; X : out Vector; Ok : out Boolean);
   function Linear_Load
     (Plate               : Plates.Plate;
      Edges               : Levy_Edge_Pair;
      Size, Rho, At_Point : Pair;
      Terms               : Natural) return Levy_Result;
   function Range_Error (Name : String; V, Lo, Hi : Real) return Error;
   function Singular return Levy_Result;
   procedure Y_Line
     (Nu, T, Ue, U : Real;
      Edges        : Levy_Edge_Pair;
      Y            : out Vec4;
      Ok           : out Boolean);
   procedure Y_Linear
     (Nu, T, U : Real;
      Edges    : Levy_Edge_Pair;
      Rho      : Pair;
      Y        : out Vec4;
      Ok       : out Boolean);

   procedure Accumulate
     (Acc : in out Vec4; Nu : Real; Y : Vec4; Wfac, Mfac, Lx : Real)
   is
      Sx : constant Real := Math.Sin (Lx);
      Cx : constant Real := Math.Cos (Lx);
   begin
      Acc (0) := Acc (0) + Wfac * Y (0) * Sx;
      Acc (1) := Acc (1) + Mfac * (Y (0) - Nu * Y (2)) * Sx;
      Acc (2) := Acc (2) + Mfac * (Nu * Y (0) - Y (2)) * Sx;
      Acc (3) := Acc (3) - (1.0 - Nu) * Mfac * Y (1) * Cx;
   end Accumulate;

   function Basis (U, U0, U1 : Real) return Basis_Set is
      V  : constant Real := U - U0;
      R  : constant Real := U1 - U;
      Ev : constant Real := Math.Exp (-V);
      Er : constant Real := Math.Exp (-R);
   begin
      return
        [[Ev, -Ev, Ev, -Ev],
         [V * Ev, (1.0 - V) * Ev, (V - 2.0) * Ev, (3.0 - V) * Ev],
         [Er, Er, Er, Er],
         [R * Er, (R - 1.0) * Er, (R - 2.0) * Er, (R - 3.0) * Er]];
   end Basis;

   function Check_At (Size, At_Point : Pair; Terms : Natural) return Error is
      E : Error := Range_Error ("at", At_Point (1), 0.0, Size (1));
   begin
      if E.Kind = Ok then
         E :=
           Range_Error ("at", At_Point (2), -(Size (2) / 2.0), Size (2) / 2.0);
      end if;
      if E.Kind = Ok and then Terms = 0 then
         E := Invalid ("terms", "must be at least 1");
      end if;
      return E;
   end Check_At;

   function Check_Size (Size : Pair) return Error is
   begin
      for I in 1 .. 2 loop
         if not (Size (I)'Valid and then Size (I) > 0.0) then
            return Invalid ("size", "must be finite and greater than 0");
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Size;

   function Cond
     (Kind : Levy_Edge; I : Natural; D : Vec4; Nu : Real) return Real is
   begin
      if I = 0 and then Kind /= Free_Edge then
         return D (0);
      end if;
      case Kind is
         when Simply_Supported_Edge =>
            return D (2);

         when Clamped_Edge          =>
            return D (1);

         when Free_Edge             =>
            if I = 0 then
               return D (2) - Nu * D (0);
            end if;
            return D (3) - (2.0 - Nu) * D (1);
      end case;
   end Cond;

   procedure Edge_Rows
     (A          : in out Matrix;
      B          : in out Vector;
      Row0, Col0 : Natural;
      Kind       : Levy_Edge;
      Bas        : Basis_Set;
      Particular : Vec4;
      Nu         : Real) is
   begin
      for I in 0 .. 1 loop
         for K in 0 .. 3 loop
            A (Row0 + I, Col0 + K) := Cond (Kind, I, Bas (K), Nu);
         end loop;
         B (Row0 + I) := -Cond (Kind, I, Particular, Nu);
      end loop;
   end Edge_Rows;

   function Eval
     (C : Vector; First : Natural; Bas : Basis_Set; Particular : Vec4)
      return Vec4
   is
      Out_V : Vec4 := Particular;
   begin
      for K in 0 .. 3 loop
         for I in 0 .. 3 loop
            Out_V (I) := Out_V (I) + C (First + K) * Bas (K) (I);
         end loop;
      end loop;
      return Out_V;
   end Eval;

   function Finish (V : Vec4) return Levy_Result
   is (if (for all Item of V => Item'Valid)
       then (False, Levy_Values (V))
       else (True, Invalid ("result", Bad_Result)));

   procedure Gauss
     (A : in out Matrix; B : in out Vector; X : out Vector; Ok : out Boolean)
   is
      N    : constant Natural := B'Length;
      P    : Natural;
      Best : Real;
      Piv  : Real;
      F    : Real;
      S    : Real;
      Tmp  : Real;
   begin
      X := [others => 0.0];
      Ok := False;
      for Col in 0 .. N - 1 loop
         P := Col;
         Best := abs A (Col, Col);
         for R in Col + 1 .. N - 1 loop
            if abs A (R, Col) > Best then
               Best := abs A (R, Col);
               P := R;
            end if;
         end loop;
         if Math.Is_NaN (Best) or else Best <= 0.0 then
            return;
         end if;
         for C in 0 .. N - 1 loop
            Tmp := A (Col, C);
            A (Col, C) := A (P, C);
            A (P, C) := Tmp;
         end loop;
         Tmp := B (Col);
         B (Col) := B (P);
         B (P) := Tmp;
         Piv := A (Col, Col);
         for R in Col + 1 .. N - 1 loop
            F := A (R, Col) / Piv;
            for C in Col .. N - 1 loop
               A (R, C) := A (R, C) - F * A (Col, C);
            end loop;
            B (R) := B (R) - F * B (Col);
         end loop;
      end loop;
      for I in reverse 0 .. N - 1 loop
         S := B (I);
         for J in I + 1 .. N - 1 loop
            S := S - A (I, J) * X (J);
         end loop;
         X (I) := S / A (I, I);
      end loop;
      Ok := True;
   end Gauss;

   function Levy_Edges_Hydrostatic
     (Plate    : Plates.Plate;
      Edges    : Levy_Edge_Pair;
      Size     : Pair;
      Q        : Pair;
      At_Point : Pair;
      Terms    : Natural) return Levy_Result
   is
      E : Error := Check_Size (Size);
   begin
      if E.Kind = Ok and then not (Q (1)'Valid and then Q (2)'Valid) then
         E := Invalid ("q", "must be finite");
      end if;
      if E.Kind = Ok then
         E := Check_At (Size, At_Point, Terms);
      end if;
      if E.Kind = Invalid_Input then
         return (True, E);
      end if;
      return Linear_Load (Plate, Edges, Size, Q, At_Point, Terms);
   end Levy_Edges_Hydrostatic;

   function Levy_Edges_Point
     (Plate    : Plates.Plate;
      Edges    : Levy_Edge_Pair;
      Size     : Pair;
      P        : Real;
      Load_At  : Pair;
      At_Point : Pair;
      Terms    : Natural) return Levy_Result
   is
      E                      : Error := Check_Size (Size);
      Acc                    : Vec4 := [others => 0.0];
      Lam, T, Pm, Mfac, Wfac : Real;
      Y                      : Vec4;
      Solved                 : Boolean;
   begin
      if E.Kind = Ok and then not P'Valid then
         E := Invalid ("p", "must be finite");
      end if;
      if E.Kind = Ok then
         E := Range_Error ("load_at", Load_At (1), 0.0, Size (1));
      end if;
      if E.Kind = Ok then
         E :=
           Range_Error
             ("load_at", Load_At (2), -(Size (2) / 2.0), Size (2) / 2.0);
      end if;
      if E.Kind = Ok and then abs Load_At (2) >= Size (2) / 2.0 then
         E := Invalid ("load_at", "the load must be inside the plate");
      end if;
      if E.Kind = Ok then
         E := Check_At (Size, At_Point, Terms);
      end if;
      if E.Kind = Invalid_Input then
         return (True, E);
      end if;
      for M in 1 .. Terms loop
         Lam := Math.Pi * Real (M) / Size (1);
         T := Lam * Size (2) * 0.5;
         Pm := 2.0 * P * Math.Sin (Lam * Load_At (1)) / Size (1);
         Mfac := Pm / Lam;
         Wfac := Pm / (Plate.D * (Lam * Lam * Lam));
         Y_Line
           (Plate.Nu,
            T,
            Lam * Load_At (2),
            Lam * At_Point (2),
            Edges,
            Y,
            Solved);
         if not Solved then
            return Singular;
         end if;
         Accumulate (Acc, Plate.Nu, Y, Wfac, Mfac, Lam * At_Point (1));
      end loop;
      return Finish (Acc);
   end Levy_Edges_Point;

   function Levy_Edges_Uniform
     (Plate    : Plates.Plate;
      Edges    : Levy_Edge_Pair;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Natural) return Levy_Result
   is
      E : Error := Check_Size (Size);
   begin
      if E.Kind = Ok and then not Q'Valid then
         E := Invalid ("q", "must be finite");
      end if;
      if E.Kind = Ok then
         E := Check_At (Size, At_Point, Terms);
      end if;
      if E.Kind = Invalid_Input then
         return (True, E);
      end if;
      return Linear_Load (Plate, Edges, Size, [Q, Q], At_Point, Terms);
   end Levy_Edges_Uniform;

   function Linear_Load
     (Plate               : Plates.Plate;
      Edges               : Levy_Edge_Pair;
      Size, Rho, At_Point : Pair;
      Terms               : Natural) return Levy_Result
   is
      Acc                       : Vec4 := [others => 0.0];
      Mf, Lam, T, C, Mfac, Wfac : Real;
      Y                         : Vec4;
      Ok                        : Boolean;
      M                         : Natural := 1;
   begin
      while M <= Terms loop
         Mf := Real (M);
         Lam := Math.Pi * Mf / Size (1);
         T := Lam * Size (2) * 0.5;
         C := 4.0 / (Mf * Math.Pi);
         Mfac := C / (Lam * Lam);
         Wfac := Mfac / (Plate.D * (Lam * Lam));
         Y_Linear (Plate.Nu, T, Lam * At_Point (2), Edges, Rho, Y, Ok);
         if not Ok then
            return Singular;
         end if;
         Accumulate (Acc, Plate.Nu, Y, Wfac, Mfac, Lam * At_Point (1));
         M := M + 2;
      end loop;
      return Finish (Acc);
   end Linear_Load;

   function Range_Error (Name : String; V, Lo, Hi : Real) return Error
   is (if V'Valid and then V >= Lo and then V <= Hi
       then (Kind => Ok)
       else Invalid (Name, "must be finite and in its stated range"));

   function Singular return Levy_Result
   is (True, Invalid ("size", "the edge system is singular for this plate"));

   procedure Y_Line
     (Nu, T, Ue, U : Real;
      Edges        : Levy_Edge_Pair;
      Y            : out Vec4;
      Ok           : out Boolean)
   is
      Zero4 : constant Vec4 := [others => 0.0];
      A     : Matrix (0 .. 7, 0 .. 7) := [others => [others => 0.0]];
      B     : Vector (0 .. 7) := [others => 0.0];
      X     : Vector (0 .. 7);
      B1    : constant Basis_Set := Basis (Ue, -T, Ue);
      B2    : constant Basis_Set := Basis (Ue, Ue, T);
   begin
      Edge_Rows (A, B, 0, 0, Edges (1), Basis (-T, -T, Ue), Zero4, Nu);
      Edge_Rows (A, B, 2, 4, Edges (2), Basis (T, Ue, T), Zero4, Nu);
      for Order in 0 .. 3 loop
         for K in 0 .. 3 loop
            A (4 + Order, K) := -B1 (K) (Order);
            A (4 + Order, 4 + K) := B2 (K) (Order);
         end loop;
         if Order = 3 then
            B (4 + Order) := 1.0;
         end if;
      end loop;
      Gauss (A, B, X, Ok);
      Y := Zero4;
      if Ok then
         if U <= Ue then
            Y := Eval (X, 0, Basis (U, -T, Ue), Zero4);
         else
            Y := Eval (X, 4, Basis (U, Ue, T), Zero4);
         end if;
      end if;
   end Y_Line;

   procedure Y_Linear
     (Nu, T, U : Real;
      Edges    : Levy_Edge_Pair;
      Rho      : Pair;
      Y        : out Vec4;
      Ok       : out Boolean)
   is
      Slope : constant Real := (Rho (2) - Rho (1)) / (2.0 * T);
      function At_U (S : Real) return Vec4
      is ([Rho (1) + Slope * (S + T), Slope, 0.0, 0.0]);
      A     : Matrix (0 .. 3, 0 .. 3) := [others => [others => 0.0]];
      B     : Vector (0 .. 3) := [others => 0.0];
      C     : Vector (0 .. 3);
   begin
      Edge_Rows (A, B, 0, 0, Edges (1), Basis (-T, -T, T), At_U (-T), Nu);
      Edge_Rows (A, B, 2, 0, Edges (2), Basis (T, -T, T), At_U (T), Nu);
      Gauss (A, B, C, Ok);
      Y := [others => 0.0];
      if Ok then
         Y := Eval (C, 0, Basis (U, -T, T), At_U (U));
      end if;
   end Y_Linear;

end Ricemath_Plates_Shells.Levy_Edges;
