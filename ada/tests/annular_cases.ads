--  Shared annular replay and property checks for each precision.
generic
   type Real is digits <>;
package Annular_Cases with SPARK_Mode => Off is --  Test float arithmetic.
   procedure Run (Path : String);
end Annular_Cases;
