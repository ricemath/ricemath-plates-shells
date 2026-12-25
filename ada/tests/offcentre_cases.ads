--  Replay and error checks of the off-centre point load on a circular plate.
generic
   type Real is digits <>;
package Offcentre_Cases with SPARK_Mode => Off is --  Test float arithmetic.
   --  Replay the rows of Path with at most Max_Terms terms; Count rows must pass.
   procedure Run (Path : String; Max_Terms : Natural; Count : Natural);
   procedure Errors;
end Offcentre_Cases;
