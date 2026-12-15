package body Ricemath_Plates_Shells.Generic_Float is

   function Exp_M1 (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
      Next : Real;
   begin
      if abs X > 0.5 then
         return Exp (X) - 1.0;
      end if;
      --  The Taylor terms decrease by at least a factor of four.
      for N in 2 .. 64 loop
         Term := Term * X / Real (N);
         Next := Sum + Term;
         exit when Next = Sum;
         Sum := Next;
      end loop;
      return Sum;
   end Exp_M1;

   function Hypot (X, Y : Real) return Real is
      Hi : constant Real := Maximum (abs X, abs Y);
      Lo : constant Real := Minimum (abs X, abs Y);
   begin
      if Hi = 0.0 then
         return 0.0;
      end if;
      return Hi * Sqrt (1.0 + (Lo / Hi) * (Lo / Hi));
   end Hypot;

   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Ln (U) * (X / (U - 1.0));
   end Ln_1p;

   function Ln_Ratio (X, Y : Real) return Real is
   begin
      if 0.5 * Y <= X and then X <= 2.0 * Y then
         return Ln_1p ((X - Y) / Y);
      end if;
      return Ln (X / Y);
   end Ln_Ratio;

end Ricemath_Plates_Shells.Generic_Float;
