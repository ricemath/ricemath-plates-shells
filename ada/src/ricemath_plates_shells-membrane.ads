--  Membrane forces of thin shells of revolution under inner pressure.
with Ricemath_Plates_Shells.Generic_Float;

generic
   type Real is digits <>;
   with package Math is new Generic_Float (Real);
package Ricemath_Plates_Shells.Membrane with
    SPARK_Mode => Off --  Membrane formulas use floating point arithmetic.
is
   type Membrane_Values is array (Natural range 0 .. 1) of Real;
   type Membrane_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Membrane_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;
   --  Result is [meridian, hoop], force/length, tension positive.
   --  P is force/area, lengths are lengths, angles are radians.
   --  Errors in order: p finite, then the other inputs as listed.
   --  All functions also reject nonfinite results with field "result".
   --  [p R/2, p R/2]; errors: p finite, radius positive finite.
   function Sphere_Pressure (P, Radius : Real) return Membrane_Result;
   --  [p R/2, p R] (axial, hoop); errors: p, radius.
   function Cylinder_Pressure (P, Radius : Real) return Membrane_Result;
   --  [p r0/c/2, p r0/c], c=cos(alpha); errors: p, alpha in [0,pi/2), r0.
   function Cone_Pressure (P, Alpha, R0 : Real) return Membrane_Result;
   --  s=sin(phi), gg=hypot(a s,b cos(phi)), r2=a/gg a;
   --  [p r2/2, p r2 (b^2-(a-b)(a+b)s^2)/(2 b^2)].
   --  Errors in order: p, a, b positive finite, phi in [0,pi].
   function Ellipsoid_Pressure (P, A, B, Phi : Real) return Membrane_Result;
   --  r=r0+a sin(phi); [p a (r+r0)/(2 r), p a/2].
   --  Errors in order: p, a positive finite, r0 finite and > a, phi finite.
   function Torus_Pressure (P, A, R0, Phi : Real) return Membrane_Result;
end Ricemath_Plates_Shells.Membrane;
