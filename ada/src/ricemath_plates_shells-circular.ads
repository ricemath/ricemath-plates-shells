--  Solid circular plates under uniform pressure.

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
package Ricemath_Plates_Shells.Circular with
    SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   type Circular_Values is array (Natural range 0 .. 4) of Real;
   type Circular_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Circular_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Return [w, dw/dr, Mr, Mt, Qr]. Use consistent force and length units.
   --  A and R are lengths; Q is force/area. W is length; slope is unitless.
   --  Mr and Mt are moments/length; Qr is force/length. Nu = Plate.Nu.
   --  Set S = (A-R)(A+R), D = Plate.D. For a clamped edge:
   --  w = Q S^2/(64 D), slope = -Q R S/(16 D),
   --  Mr = Q((3+Nu)S-2 A^2)/16, Mt = Q((1+3 Nu)S-2 Nu A^2)/16.
   --  For a simply supported edge:
   --  w = Q S(4 A^2/(1+Nu)+S)/(64 D),
   --  slope = -Q R(2 A^2/(1+Nu)+S)/(16 D), Mr = Q(3+Nu)S/16,
   --  Mt = Q(2(1-Nu)A^2+(1+3 Nu)S)/16. Both use Qr = -Q R/2.
   --  Check A, Q, R in order. Invalid_Input names "a" unless finite and > 0,
   --  "q" unless finite, "r" unless finite in [0,A], or "a" for overflow.
   --  The operations follow src/circular.rs, including near-edge subtraction.
   function Circular_Uniform
     (Plate : Plates.Plate; Support : Edge; A, Q, R : Real)
      return Circular_Result;
end Ricemath_Plates_Shells.Circular;
