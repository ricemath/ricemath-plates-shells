--  Given membrane and Navier fixtures, replay both precisions and Rust tests.
generic
   type Real is digits <>;
package Membrane_Navier_Cases with SPARK_Mode => Off is --  Test arithmetic.
   procedure Run (Path : String);
end Membrane_Navier_Cases;
