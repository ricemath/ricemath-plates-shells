with AUnit.Reporter.Text;
with AUnit.Run;
with Plates_Suite;

procedure Test_Runner is
   procedure Run is new AUnit.Run.Test_Runner (Plates_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
