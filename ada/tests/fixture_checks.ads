with AUnit.Test_Fixtures;

package Fixture_Checks is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Reader (Test : in out Fixture);
   procedure Check_Replay (Test : in out Fixture);
end Fixture_Checks;
