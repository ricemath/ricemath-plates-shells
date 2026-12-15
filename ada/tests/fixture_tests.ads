with AUnit.Test_Fixtures;

package Fixture_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Test_Reader (F : in out Fixture);
   procedure Test_Bad_Row (F : in out Fixture);
   procedure Test_Comparison (F : in out Fixture);
   procedure Test_Reader_Edges (F : in out Fixture);
   procedure Test_Replay (F : in out Fixture);
end Fixture_Tests;
