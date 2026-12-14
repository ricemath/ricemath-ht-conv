with AUnit.Test_Fixtures;

package Api_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_Api (Test : in out Fixture);
end Api_Tests;
