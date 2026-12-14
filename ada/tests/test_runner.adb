with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Chem_Props_Suite;

procedure Test_Runner is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Chem_Props_Suite.Test);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
begin
   Status := Run (Reporter);
   if Status /= AUnit.Success then
      raise Program_Error with "Ada tests failed";
   end if;
end Test_Runner;
