--  Long thin cylinder under an edge moment and an edge shear force.

with Ricemath_Plates_Shells.Generic_Float;

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
   with package Math is new Generic_Float (Real);
package Ricemath_Plates_Shells.Cylinder_Edge with
    SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   type Edge_Values is array (Natural range 0 .. 3) of Real;
   type Edge_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Edge_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Return [w, slope, Mx, Qx] at distance X from the loaded edge.
   --  Radius, X are lengths. Loads M0, Q0: moment and force per unit
   --  length of circumference. W is length, slope is unitless.
   --  Be^4 = 3 (1-Nu^2)/(Radius^2 H^2), F1 = e^(-Be X) cos(Be X),
   --  F2 = e^(-Be X) sin(Be X), D = Plate.D:
   --  w = (Be M0 (F2-F1) - Q0 F1)/(2 Be^3 D),
   --  slope = (2 Be M0 F1 + Q0 (F1+F2))/(2 Be^2 D),
   --  Mx = M0 (F1+F2) + Q0/Be F2, Qx = Q0 (F1-F2) - 2 Be M0 F2.
   --  Errors, in order: "radius" unless finite and > 0, "m0" or "q0" unless
   --  finite, "x" unless finite and >= 0, "result" for a result that is not
   --  finite.
   function Cylinder_Edge
     (Plate : Plates.Plate; Radius, M0, Q0, X : Real) return Edge_Result;
end Ricemath_Plates_Shells.Cylinder_Edge;
