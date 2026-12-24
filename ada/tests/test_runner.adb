with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with AUnit.Test_Cases;
with Chem_Props_Suite;
with Compound_Suite;
with Doc_Suite;
with Inverse_Suite;
with Loader_Suite;
with Uncertain_Suite;
with Vapor_Cs_Suite;

procedure Test_Runner is

   use type AUnit.Status;

   Main_Test : constant AUnit.Test_Cases.Test_Case_Access :=
     new Chem_Props_Suite.Test;

   Compound_Test : constant AUnit.Test_Cases.Test_Case_Access :=
     new Compound_Suite.Test;

   Loader_Test : constant AUnit.Test_Cases.Test_Case_Access :=
     new Loader_Suite.Test;

   Vapor_Cs_Test : constant AUnit.Test_Cases.Test_Case_Access :=
     new Vapor_Cs_Suite.Test;

   Doc_Test : constant AUnit.Test_Cases.Test_Case_Access :=
     new Doc_Suite.Test;

   Inverse_Test : constant AUnit.Test_Cases.Test_Case_Access :=
     new Inverse_Suite.Test;

   Uncertain_Test : constant AUnit.Test_Cases.Test_Case_Access :=
     new Uncertain_Suite.Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Main_Test);
      Result.Add_Test (Compound_Test);
      Result.Add_Test (Loader_Test);
      Result.Add_Test (Vapor_Cs_Test);
      Result.Add_Test (Doc_Test);
      Result.Add_Test (Inverse_Test);
      Result.Add_Test (Uncertain_Test);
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
