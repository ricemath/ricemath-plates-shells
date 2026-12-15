--  Math for the native Ada port. Elementary functions use the Ada runtime.
with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
package Ricemath_Plates_Shells.Generic_Float with
    SPARK_Mode => Off  --  Elementary functions use floating point.
is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi      : constant Real := Real (Long_Float (Ada.Numerics.Pi));
   Epsilon : constant Real := Real'Model_Epsilon;

   function Sqrt (X : Real) return Real renames Elementary.Sqrt;
   function Ln (X : Real) return Real renames Elementary.Log;
   function Exp (X : Real) return Real renames Elementary.Exp;
   function Sin (X : Real) return Real renames Elementary.Sin;
   function Cos (X : Real) return Real renames Elementary.Cos;
   function Absolute (X : Real) return Real
   is (abs X);
   function Minimum (X, Y : Real) return Real
   is (if X < Y then X else Y);
   function Maximum (X, Y : Real) return Real
   is (if X > Y then X else Y);
   function Is_Finite (X : Real) return Boolean
   is (X'Valid);

   function Is_NaN (X : Real) return Boolean
   is (X /= X);

   --  Preserve relative accuracy when X is close to zero.
   function Ln_1p (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   --  Scale before squaring to avoid intermediate overflow and underflow.
   function Hypot (X, Y : Real) return Real;
   --  Use the Rust subtraction and division order near equal arguments.
   function Ln_Ratio (X, Y : Real) return Real;
end Ricemath_Plates_Shells.Generic_Float;
