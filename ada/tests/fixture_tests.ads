with AUnit.Test_Fixtures;
package Fixture_Tests with SPARK_Mode => Off is -- Test float arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Run (F : in out Fixture);
end Fixture_Tests;
