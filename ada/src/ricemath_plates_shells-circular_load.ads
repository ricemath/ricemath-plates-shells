--  Solid circular plates under a point load and under a load on a disk.

with Ricemath_Plates_Shells.Generic_Float;

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
   with package Math is new Generic_Float (Real);
package Ricemath_Plates_Shells.Circular_Load with
    SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   type Load_Values is array (Natural range 0 .. 4) of Real;
   type Load_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Load_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Return [w, slope, Mr, Mt, Qr] at radius R for a point force P at the
   --  centre. A, R are lengths, P is force, W is length, slope is unitless,
   --  Mr, Mt are moments/length, Qr is force/length. Qr = -P/(2 Pi R).
   --  Rho = R/A, Lg = ln(R/A), Om = (A-R)/A*((A+R)/A), D = Plate.D.
   --  Clamped: w = P A^2/(16 Pi D) (2 Rho^2 Lg + Om), slope = P R Lg/(4 Pi D).
   --  Simply supported: w = P A^2/(16 Pi D) ((3+Nu)/(1+Nu) Om + 2 Rho^2 Lg).
   --  Errors, in order: "a" unless finite and > 0, "p" unless finite,
   --  "r" unless finite and in (0, A], "r" for a result that is not finite.
   function Circular_Point
     (Plate : Plates.Plate; Support : Edge; A, P, R : Real)
      return Load_Result;

   --  Return [w, slope, Mr, Mt, Qr] at radius R for the pressure Q on the
   --  disk of radius C. Lengths A, C, R; Q is force/area; units as above.
   --  Slope inside the disk is Q A^3/(16 D) (Rho^3 + K1 Rho); Qr = -Q R/2
   --  for R <= C and -Q C^2/(2 R) outside. G = C/A, Rho = R/A.
   --  Errors, in order: "a" unless finite and > 0, "q" unless finite,
   --  "c" unless finite and in (0, A], "r" unless finite and in [0, A],
   --  "q" for a result that is not finite.
   function Circular_Patch
     (Plate : Plates.Plate; Support : Edge; A, Q, C, R : Real)
      return Load_Result;
end Ricemath_Plates_Shells.Circular_Load;
