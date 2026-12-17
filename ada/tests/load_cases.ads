--  Replay and example checks of the circular load and cylinder edge packages.
generic
   type Real is digits <>;
package Load_Cases with SPARK_Mode => Off is --  Test float arithmetic.
   procedure Run (Path : String);
end Load_Cases;
