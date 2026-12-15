with AUnit.Test_Fixtures;

package Fixture_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Run (F : in out Fixture);
end Fixture_Tests;
