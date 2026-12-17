--  Given dome and Levy fixtures, replay both precisions and Rust properties.
generic
   type Real is digits <>;
package Dome_Levy_Cases with SPARK_Mode => Off is --  Test float arithmetic.
   procedure Run (Path : String);
end Dome_Levy_Cases;
