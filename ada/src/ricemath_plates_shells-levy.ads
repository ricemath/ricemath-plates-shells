--  Levy odd partial sums with exponential ratios that avoid cosh overflow.
with Interfaces;
with Ricemath_Plates_Shells.Generic_Float;

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
   with package Math is new Generic_Float (Real);
package Ricemath_Plates_Shells.Levy with
    SPARK_Mode => Off --  Plate series use floating point arithmetic.
is
   type Pair is array (Natural range 0 .. 1) of Real;
   type Levy_Values is array (Natural range <>) of Real;
   subtype Four_Values is Levy_Values (0 .. 3);
   type Levy_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Four_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;
   --  Sum odd m<=Terms: w=q_m/(D lam^4) Y(lam y) sin(lam x).
   --  lam=m pi/a, q_m=4q/(m pi), t=lam b/2; Y=1+A cosh(s)+B s sinh(s).
   --  Supported: B=1/(2 cosh(t)), A=-(2+t tanh(t))/(2 cosh(t)).
   --  Size=[a,b], At_Point=[x,y], w: length; Q: force/area; moments: force.
   --  Return [w,-D(w_xx+nu w_yy),-D(w_yy+nu w_xx),-D(1-nu)w_xy].
   --  Errors in order: size positive finite, q finite, at in [0,a]x[-b/2,b/2],
   --  terms>=1, result finite. These checks also apply to Levy_Clamped.
   function Levy_Simply_Supported
     (Plate    : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Interfaces.Unsigned_32) return Levy_Result;
   --  Same units and series; y edges clamped, x edges supported.
   --  B=sinh(t)/(t+sinh(t)cosh(t)), A=-(sinh(t)+t cosh(t))/(t+sinh(t)cosh(t)).
   function Levy_Clamped
     (Plate    : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Interfaces.Unsigned_32) return Levy_Result;
end Ricemath_Plates_Shells.Levy;
