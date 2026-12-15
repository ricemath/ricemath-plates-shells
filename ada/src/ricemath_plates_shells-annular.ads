--  Annular plates with a free inner edge and an outer support.

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
package Ricemath_Plates_Shells.Annular with
    SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   type Annular_Values is array (Natural range 0 .. 4) of Real;
   type Annular_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Annular_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Return [w, dw/dr, Mr, Mt, Qr] for pressure Q on B <= R <= A.
   --  Use consistent units. A, B, R and w are lengths; Q is force/area.
   --  Slope is unitless; Mr and Mt are moments/length; Qr is force/length.
   --  With rho=R/A, beta=B/A, L=ln(R/A), D=Plate.D:
   --  slope = Q A^3/(16 D) (rho^3-4 beta^2 rho L+c1 rho+c2/rho).
   --  The constants set Mr(B)=0 and slope(A)=0 or Mr(A)=0.
   --  w=-integral_R^A slope(s) ds; Mr=-D(slope'+Nu slope/R),
   --  Mt=-D(slope/R+Nu slope'); Qr=-Q(R^2-B^2)/(2 R).
   --  Check A, B, Q, R in order. Invalid_Input names "a" unless finite
   --  and > 0, "b" unless finite in (0,A), "q" unless finite,
   --  "r" unless finite in [B,A], or "result" for a nonfinite output.
   function Annular_Uniform
     (Plate : Plates.Plate; Support : Edge; A, B, Q, R : Real)
      return Annular_Result;

   --  Return [w, dw/dr, Mr, Mt, Qr] for total force P on the inner edge B.
   --  Use the units above, with P in force units, not force/length.
   --  With rho=R/A, L=ln(R/A), D=Plate.D:
   --  slope = P A/(4 pi D) (rho L+c1 rho+c2/rho).
   --  The constants set Mr(B)=0 and slope(A)=0 or Mr(A)=0.
   --  w=-integral_R^A slope(s) ds; Mr=-D(slope'+Nu slope/R),
   --  Mt=-D(slope/R+Nu slope'); Qr=-P/(2 pi R).
   --  Check A, B, P, R in order. Invalid_Input names "a" unless finite
   --  and > 0, "b" unless finite in (0,A), "p" unless finite,
   --  "r" unless finite in [B,A], or "result" for a nonfinite output.
   function Annular_Inner_Load
     (Plate : Plates.Plate; Support : Edge; A, B, P, R : Real)
      return Annular_Result;
end Ricemath_Plates_Shells.Annular;
