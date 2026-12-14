with Ada.Environment_Variables;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Chem_Props;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with AUnit.Test_Cases;

procedure Test_Runner is

   package Chem_Props_Suite is

      type Test is new AUnit.Test_Cases.Test_Case with null record;

      overriding
      procedure Register_Tests (T : in out Test);

      overriding
      function Name (T : Test) return AUnit.Message_String;

   end Chem_Props_Suite;

   package body Chem_Props_Suite is

      use AUnit.Assertions;

      package Float_Constants is new
        Ricemath_Chem_Props.Real_Constants (Float);
      package Long_Constants is new
        Ricemath_Chem_Props.Real_Constants (Long_Float);

      --  The version line of Cargo.toml, read from the path in the variable.
      function Cargo_Version return String is
         Var  : constant String := "RICEMATH_CARGO_TOML";
         Path : constant String :=
           (if Ada.Environment_Variables.Exists (Var)
            then Ada.Environment_Variables.Value (Var)
            else "Cargo.toml");
         File : Ada.Text_IO.File_Type;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 11
                 and then Line (Line'First .. Line'First + 9) = "version = "
               then
                  Ada.Text_IO.Close (File);
                  return Line (Line'First + 11 .. Line'Last - 1);
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         return "";
      end Cargo_Version;

      procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         Assert
           (Ricemath_Chem_Props.Version = Cargo_Version,
            "Version differs from Cargo.toml: " & Cargo_Version);
      end Test_Version;

      procedure Test_Invalid_Text (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         E : constant Ricemath_Chem_Props.Error :=
           Ricemath_Chem_Props.Invalid ("t", "must be finite");
      begin
         Assert
           (Ricemath_Chem_Props.Message (E)
            = "invalid input t: must be finite",
            "wrong text: " & Ricemath_Chem_Props.Message (E));
      end Test_Invalid_Text;

      procedure Test_No_Value_Text
        (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         E : constant Ricemath_Chem_Props.Error :=
           Ricemath_Chem_Props.Absent ("overflow");
      begin
         Assert
           (Ricemath_Chem_Props.Message (E) = "no value: overflow",
            "wrong text: " & Ricemath_Chem_Props.Message (E));
      end Test_No_Value_Text;

      procedure Same (Actual, Expected : Long_Float; Name : String) is
      begin
         Assert
           (Actual = Expected,
            Name
            & " differs from the Rust value: "
            & Actual'Image
            & " /= "
            & Expected'Image);
      end Same;

      procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Rust_R : constant Long_Float := 8.314_462_618_153_24;
      begin
         Same
           (Long_Float (Ricemath_Chem_Props.Inchikey_Len),
            27.0,
            "Inchikey_Len");
         Same
           (Long_Float (Long_Constants.Gas_Constant), Rust_R, "Long_Float R");
         --  A static Ada conversion can keep extra precision. Round to Float.
         Same
           (Long_Float (Float_Constants.Gas_Constant),
            Long_Float (Float'Machine (Float (Rust_R))),
            "Float R");
         Assert
           (Ricemath_Chem_Props.Form'Pos (Ricemath_Chem_Props.Shomate) = 11,
            "Form has 12 values");
      end Test_Constants;

      overriding
      procedure Register_Tests (T : in out Test) is
         use AUnit.Test_Cases.Registration;
      begin
         Register_Routine
           (T, Test_Version'Access, "Version equals Cargo.toml");
         Register_Routine
           (T, Test_Invalid_Text'Access, "InvalidInput text equals Rust");
         Register_Routine
           (T, Test_No_Value_Text'Access, "NoValue text equals Rust");
         Register_Routine
           (T,
            Test_Constants'Access,
            "Constants equal Rust, both float types");
      end Register_Tests;

      overriding
      function Name (T : Test) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Ricemath_Chem_Props");
      end Name;

   end Chem_Props_Suite;

   use type AUnit.Status;

   Main_Test : constant AUnit.Test_Cases.Test_Case_Access :=
     new Chem_Props_Suite.Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Main_Test);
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
