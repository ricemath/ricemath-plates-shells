with Ricemath_Plates_Shells.Circular_Load;

package body Ricemath_Plates_Shells.Circular_Offcentre
  with SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   package Load is new
     Ricemath_Plates_Shells.Circular_Load (Real, Plates, Math);

   One     : constant Real := Real (Long_Float'(1.0));
   Two     : constant Real := Real (Long_Float'(2.0));
   Three   : constant Real := Real (Long_Float'(3.0));
   Four    : constant Real := Real (Long_Float'(4.0));
   Six     : constant Real := Real (Long_Float'(6.0));
   Eight   : constant Real := Real (Long_Float'(8.0));
   Sixteen : constant Real := Real (Long_Float'(16.0));

   --  A radial mode value and its first two derivatives with respect to x.
   type Radial is record
      U, D1, D2 : Real := 0.0;
   end record;
   type Triple is array (1 .. 3) of Real;
   type Pair is record
      E, F : Real;
   end record;

   function Fail (Name, Reason : String) return Offcentre_Result
   is (True, Invalid (Name, Reason));

   procedure Add3 (M : in out Radial; U, D1, D2 : Real);

   function Check
     (A, P, C : Real; At_Point : Point; Terms : Natural)
      return Offcentre_Result;

   --  The coefficients of x^n and x^(n+2) that cancel the edge state K.
   function Edge_Pair
     (Clamped : Boolean; Nu, N : Real; K : Triple) return Pair;

   --  The jump part of the modes 0 and 1, with its first two derivatives.
   function H_Low (N : Natural; Y : Real) return Triple;

   --  The mode N >= 2. Pow = [xi^n, x^n, q^n]; q = xi/x if x >= xi,
   --  else x/xi.
   function High_Mode
     (N : Natural; Clamped : Boolean; Nu : Real; Pow : Triple; Xi, X : Real)
      return Radial;

   function Low_Mode
     (N : Natural; Clamped : Boolean; Nu, Xi, X : Real) return Radial;

   --  Add V, a term proportional to X ** Pw.
   procedure Power (M : in out Radial; V, Pw, X : Real);

   procedure Add3 (M : in out Radial; U, D1, D2 : Real) is
   begin
      M.U := M.U + U;
      M.D1 := M.D1 + D1;
      M.D2 := M.D2 + D2;
   end Add3;

   function Check
     (A, P, C : Real; At_Point : Point; Terms : Natural)
      return Offcentre_Result
   is
      R     : constant Real := At_Point (0);
      Theta : constant Real := At_Point (1);
   begin
      if not (A'Valid and then A > 0.0) then
         return Fail ("a", "must be finite and greater than 0");
      elsif not P'Valid then
         return Fail ("p", "must be finite");
      elsif not (C'Valid and then C >= 0.0 and then C < A) then
         return Fail ("c", "must be finite and in [0, a)");
      elsif not (R'Valid and then R > 0.0 and then R <= A and then Theta'Valid)
      then
         return Fail ("at", "r must be finite and in (0, a]");
      elsif R = C and then Math.Cos (Theta) = One then
         return Fail ("at", "the moments are infinite at the load point");
      elsif Terms < 1 then
         return Fail ("terms", "must be at least 1");
      end if;
      return (False, [others => 0.0]);
   end Check;

   function Circular_Offcentre
     (Plate    : Plates.Plate;
      Support  : Edge;
      A, P, C  : Real;
      At_Point : Point;
      Terms    : Natural) return Offcentre_Result
   is
      Checked           : constant Offcentre_Result :=
        Check (A, P, C, At_Point, Terms);
      Is_Clamped        : constant Boolean := Support = Clamped;
      Nu                : constant Real := Plate.Nu;
      X                 : constant Real := At_Point (0) / A;
      Xi                : constant Real := C / A;
      Ratio             : constant Real :=
        (if X >= Xi then Xi / X else X / Xi);
      Ct                : constant Real := Math.Cos (At_Point (1));
      St                : constant Real := Math.Sin (At_Point (1));
      S, Xn, Rn, Cn, Sn : Real := 0.0;
      Sw, Sr, Sh, Sq    : Real := 0.0;
      Two_Pi            : constant Real := Two * Math.Pi;
      K                 : constant Real := -(P / Two_Pi);
      V                 : Offcentre_Values;
   begin
      if Checked.Failed then
         return Checked;
      end if;
      if C = 0.0 then
         declare
            Centre : constant Load.Load_Result :=
              Load.Circular_Point (Plate, Support, A, P, At_Point (0));
         begin
            if Centre.Failed then
               return (True, Centre.Failure);
            end if;
            return
              (False,
               [Centre.Value (0), Centre.Value (2), Centre.Value (3), 0.0]);
         end;
      end if;
      S := One;
      Xn := One;
      Rn := One;
      Cn := One;
      Sn := 0.0;
      for N in 0 .. Terms loop
         declare
            Nf     : constant Real := Real (N);
            M      : constant Radial :=
              (if N < 2
               then Low_Mode (N, Is_Clamped, Nu, Xi, X)
               else High_Mode (N, Is_Clamped, Nu, [S, Xn, Rn], Xi, X));
            E      : constant Real := (if N = 0 then One else Two);
            Tan    : constant Real := M.D1 / X - Nf * Nf * M.U / (X * X);
            Next_C : constant Real := Cn * Ct - Sn * St;
         begin
            Sw := Sw + E * M.U * Cn;
            Sr := Sr + E * (M.D2 + Nu * Tan) * Cn;
            Sh := Sh + E * (Tan + Nu * M.D2) * Cn;
            Sq := Sq + E * Nf * (M.U / (X * X) - M.D1 / X) * Sn;
            S := S * Xi;
            Xn := Xn * X;
            Rn := Rn * Ratio;
            Sn := Sn * Ct + Cn * St;
            Cn := Next_C;
         end;
      end loop;
      V :=
        [P * A * A / (Two_Pi * Plate.D) * Sw,
         K * Sr,
         K * Sh,
         K * (One - Nu) * Sq];
      if (for all Item of V => Item'Valid) then
         return (False, V);
      end if;
      return Fail ("result", "the result is outside the finite range");
   end Circular_Offcentre;

   function Edge_Pair (Clamped : Boolean; Nu, N : Real; K : Triple) return Pair
   is
      F, M1, M2 : Real;
   begin
      if Clamped then
         F := (N * K (1) - K (2)) / Two;
      else
         M1 := N * (N - One + Nu);
         M2 := (N + Two) * (N + One + Nu);
         F := (M1 * K (1) - K (3) - Nu * K (2)) / (M2 - M1);
      end if;
      return (-K (1) - F, F);
   end Edge_Pair;

   function H_Low (N : Natural; Y : Real) return Triple is
      L : constant Real := Math.Ln (Y);
   begin
      if N = 0 then
         return
           [(One + L + (L - One) * Y * Y) / Four,
            (One / Y + Y * (Two * L - One)) / Four,
            (Two * L + One - One / (Y * Y)) / Four];
      end if;
      return
        [(Y * Y * Y - One / Y - Four * Y * L) / Sixteen,
         (Three * Y * Y + One / (Y * Y) - Four * L - Four) / Sixteen,
         (Six * Y - Two / (Y * Y * Y) - Four / Y) / Sixteen];
   end H_Low;

   function High_Mode
     (N : Natural; Clamped : Boolean; Nu : Real; Pow : Triple; Xi, X : Real)
      return Radial
   is
      Nf : constant Real := Real (N);
      C1 : constant Real := -(One / (Eight * Nf * (Nf - One)));
      C2 : constant Real := One / (Eight * Nf * (Nf + One));
      Ch : constant Real := -(C2 * Xi * Xi);
      Dh : constant Real := -C1;
      Ab : constant Pair :=
        Edge_Pair
          (Clamped,
           Nu,
           Nf,
           [Ch + Dh,
            -(Nf * Ch) + (Two - Nf) * Dh,
            Nf * (Nf + One) * Ch + (Nf - One) * (Nf - Two) * Dh]);
      S  : constant Real := Pow (1);
      Xn : constant Real := Pow (2);
      Rn : constant Real := Pow (3);
      M  : Radial;
   begin
      Power (M, Ab.E * S * Xn, Nf, X);
      Power (M, Ab.F * S * Xn * X * X, Nf + Two, X);
      if X >= Xi then
         Power (M, Ch * Rn, -Nf, X);
         Power (M, Dh * X * X * Rn, Two - Nf, X);
      else
         declare
            Z : constant Real := X / Xi;
         begin
            Power (M, -(C1 * Xi * Xi * Rn), Nf, X);
            Power (M, -(C2 * Xi * Xi * Rn * Z * Z), Nf + Two, X);
         end;
      end if;
      return M;
   end High_Mode;

   function Low_Mode
     (N : Natural; Clamped : Boolean; Nu, Xi, X : Real) return Radial
   is
      Nf   : constant Real := Real (N);
      Edge : constant Triple := H_Low (N, One / Xi);
      Ab   : constant Pair :=
        Edge_Pair
          (Clamped, Nu, Nf, [Xi * Xi * Edge (1), Xi * Edge (2), Edge (3)]);
      Xn   : constant Real := (if N = 0 then One else X);
      M    : Radial;
   begin
      Power (M, Ab.E * Xn, Nf, X);
      Power (M, Ab.F * Xn * X * X, Nf + Two, X);
      if X > Xi then
         declare
            H : constant Triple := H_Low (N, X / Xi);
         begin
            Add3 (M, Xi * Xi * H (1), Xi * H (2), H (3));
         end;
      end if;
      return M;
   end Low_Mode;

   procedure Power (M : in out Radial; V, Pw, X : Real) is
   begin
      Add3 (M, V, V * Pw / X, V * Pw * (Pw - One) / (X * X));
   end Power;
end Ricemath_Plates_Shells.Circular_Offcentre;
