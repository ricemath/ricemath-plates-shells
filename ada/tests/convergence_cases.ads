--  Given the closed-form series of tests/convergence.rs, check both methods.
generic
   type Real is digits <>;
package Convergence_Cases with SPARK_Mode => Off is --  Test arithmetic.
   procedure Run;
end Convergence_Cases;
