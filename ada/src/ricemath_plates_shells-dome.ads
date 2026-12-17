--  Dome membrane resultants, tension positive, in one consistent unit system.
with Ricemath_Plates_Shells.Generic_Float;

generic
   type Real is digits <>;
   with package Math is new Generic_Float (Real);
package Ricemath_Plates_Shells.Dome with
    SPARK_Mode => Off --  Membrane formulas use floating point arithmetic.
is
   type Dome_Values is array (Natural range 0 .. 1) of Real;
   type Dome_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Dome_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;
   --  [-g R/c, g R (1/c-cos(phi))], c=2 cos^2(phi/2).
   --  G is force/shell area, Radius length, Phi radians; output force/length.
   --  Errors in order: g finite, radius positive finite, phi in [0,pi).
   --  All functions also reject nonfinite results with field "result".
   function Spherical_Dome_Weight (G, Radius, Phi : Real) return Dome_Result;
   --  [-s R/2, -(s R/2) cos(2 phi)], S force/horizontal area.
   --  Radius length, Phi radians; output force/length.
   --  Errors in order: s finite, radius positive finite, phi in [0,pi/2].
   function Spherical_Dome_Snow (S, Radius, Phi : Real) return Dome_Result;
   --  [-g s/cos(alpha)/2, -g s sin^2(alpha)/cos(alpha)].
   --  G force/shell area, S length, Alpha radians; output force/length.
   --  Errors in order: g finite, alpha in [0,pi/2), s finite nonnegative.
   function Conical_Roof_Weight (G, Alpha, S : Real) return Dome_Result;
end Ricemath_Plates_Shells.Dome;
