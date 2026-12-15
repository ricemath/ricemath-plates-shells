--  Navier double sine series of a simply supported rectangular plate.
with Interfaces;
with Ricemath_Plates_Shells.Generic_Float;

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
   with package Math is new Generic_Float (Real);
package Ricemath_Plates_Shells.Navier with
    SPARK_Mode => Off --  Plate series use floating point arithmetic.
is
   subtype Count is Interfaces.Unsigned_32;
   type Pair is array (Natural range 0 .. 1) of Real;
   type Quad is array (Natural range 0 .. 3) of Real;
   type Navier_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Quad;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;
   --  Plate 0<=x<=a, 0<=y<=b, Size=[a,b], At_Point=[x,y]; all edges supported.
   --  Result [w, Mx, My, Mxy]: w length, moments force; Q force/area.
   --  Mx=-D(w_xx+nu w_yy), My=-D(w_yy+nu w_xx), Mxy=-D(1-nu)w_xy.
   --  Partial sum m,n=1..Terms (odd only for uniform and patch), m outer.
   --  Term: g=cmn/(pi^2 s2^2), s2=(m/a)^2+(n/b)^2, w+=g/pi^2/D sin sin.
   --  Errors in order: size positive finite, q finite, patch, at, terms.
   --  All functions also reject nonfinite results with field "result".
   --  cmn=16 q/pi^2/(m n).
   function Navier_Uniform
     (P        : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Count) return Navier_Result;
   --  Patch=[xi,eta,u,v]: centre and sides; u,v>0 and patch inside plate.
   --  cmn=16 q/pi^2/(m n) sin(m pi xi/a) sin(n pi eta/b)
   --  sin(m pi u/2a) sin(n pi v/2b).
   function Navier_Patch
     (P        : Plates.Plate;
      Size     : Pair;
      Q        : Real;
      Patch    : Quad;
      At_Point : Pair;
      Terms    : Count) return Navier_Result;
   --  Load=[xi,eta] inside the plate, force Pf; cmn=4 pf/a/b sin sin.
   --  Error name "pf" is "p" as in Rust.
   function Navier_Point
     (P        : Plates.Plate;
      Size     : Pair;
      Pf       : Real;
      Load     : Pair;
      At_Point : Pair;
      Terms    : Count) return Navier_Result;
end Ricemath_Plates_Shells.Navier;
