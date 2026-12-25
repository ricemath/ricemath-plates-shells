--  Solid circular plate under a point force that is not at the centre.

with Ricemath_Plates_Shells.Generic_Float;

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
   with package Math is new Generic_Float (Real);
package Ricemath_Plates_Shells.Circular_Offcentre with
    SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   type Offcentre_Values is array (Natural range 0 .. 3) of Real;
   type Point is array (Natural range 0 .. 1) of Real;
   type Offcentre_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Offcentre_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Return [w, Mr, Mt, Mrt] at the point At_Point = [R, Theta] of a plate
   --  of radius A under the force P at the radius C on the line Theta = 0.
   --  Theta is in radians. The result is the partial sum of a Fourier series
   --  over the harmonics 0 .. Terms: use more Terms when R is close to C.
   --  With C = 0 the result is Circular_Point with Mrt = 0.
   --  Errors, in order: "a" unless finite and > 0, "p" unless finite,
   --  "c" unless finite and in [0, A), "at" unless R is in (0, A] and Theta
   --  is finite, "at" at the load point, "terms" if Terms < 1, "result" for
   --  a result that is not finite.
   function Circular_Offcentre
     (Plate    : Plates.Plate;
      Support  : Edge;
      A, P, C  : Real;
      At_Point : Point;
      Terms    : Natural) return Offcentre_Result;
end Ricemath_Plates_Shells.Circular_Offcentre;
