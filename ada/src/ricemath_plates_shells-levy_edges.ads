--  Levy plates with the edges x = 0, a simply supported and any pair of
--  simply supported, clamped or free edges at y = -b/2 and y = +b/2.

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
package Ricemath_Plates_Shells.Levy_Edges with
    SPARK_Mode => Off  --  The series use floating point arithmetic.
is
   type Levy_Edge is (Simply_Supported_Edge, Clamped_Edge, Free_Edge);

   --  The pair is in the order [y = -b/2, y = +b/2].
   type Levy_Edge_Pair is array (1 .. 2) of Levy_Edge;
   type Pair is array (1 .. 2) of Real;
   type Levy_Values is array (Natural range 0 .. 3) of Real;

   type Levy_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Levy_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Return the partial sum [w, mx, my, mxy] over odd m <= Terms for
   --  the pressure Q. Size is [a, b] and At_Point is [x, y]; use one
   --  length unit, Q in force/area. Invalid_Input names "size", "q",
   --  "at" and "terms" in that order, or "result".
   function Levy_Edges_Uniform
     (Plate    : Plates.Plate;
      Edges    : Levy_Edge_Pair;
      Size     : Pair;
      Q        : Real;
      At_Point : Pair;
      Terms    : Natural) return Levy_Result;

   --  The pressure is linear in y: Q (1) at y = -b/2, Q (2) at y = +b/2.
   function Levy_Edges_Hydrostatic
     (Plate    : Plates.Plate;
      Edges    : Levy_Edge_Pair;
      Size     : Pair;
      Q        : Pair;
      At_Point : Pair;
      Terms    : Natural) return Levy_Result;

   --  The partial sum over all m <= Terms for the force P at Load_At.
   --  Load_At (2) must be inside (-b/2, b/2). Do not evaluate the moments
   --  at the load point. Errors also name "p" and "load_at".
   function Levy_Edges_Point
     (Plate    : Plates.Plate;
      Edges    : Levy_Edge_Pair;
      Size     : Pair;
      P        : Real;
      Load_At  : Pair;
      At_Point : Pair;
      Terms    : Natural) return Levy_Result;
end Ricemath_Plates_Shells.Levy_Edges;
