--  Annular plates with an independent edge condition at each edge.

generic
   type Real is digits <>;
   with package Plates is new Generic_Plate (Real);
package Ricemath_Plates_Shells.Annular_Edges with
    SPARK_Mode => Off  --  The closed forms use floating point arithmetic.
is
   --  Simply supported: w = Mr = 0. Clamped: w = slope = 0.
   --  Guided: slope = Qr = 0. Free: Mr = Qr = 0.
   type Annular_Edge is
     (Simply_Supported_Edge, Clamped_Edge, Guided_Edge, Free_Edge);

   --  The pair is in the order [inner, outer].
   type Edge_Pair is array (1 .. 2) of Annular_Edge;

   type Edge_Values is array (Natural range 0 .. 4) of Real;

   type Edge_Result (Failed : Boolean := False) is record
      case Failed is
         when False =>
            Value : Edge_Values;

         when True =>
            Failure : Error (Invalid_Input);
      end case;
   end record;

   --  Return [w, slope, Mr, Mt, Qr] for pressure Q on B <= R <= A.
   --  Use consistent units: Q is force/area, w is length, slope is
   --  radians, Mr and Mt are moments/length, Qr is force/length.
   --  At least one edge must be simply supported or clamped.
   --  The work is in Long_Float. Invalid_Input names "edges", "a", "b",
   --  "q" or "r" in that order, or "result" for a singular system or
   --  a nonfinite output.
   function Annular_Uniform_Edges
     (Plate : Plates.Plate; Edges : Edge_Pair; A, B, Q, R : Real)
      return Edge_Result;

   --  Return [w, slope, Mr, Mt, Qr] for the total force P spread on the
   --  ring at radius C. Units and errors are as above; "p" and "c"
   --  (finite in [B, A]) are also checked. At R = C the shear is the
   --  outer-side limit.
   function Annular_Ring
     (Plate : Plates.Plate; Edges : Edge_Pair; A, B, P, C, R : Real)
      return Edge_Result;
end Ricemath_Plates_Shells.Annular_Edges;
