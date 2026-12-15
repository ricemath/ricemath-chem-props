with Ada.Environment_Variables;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Chem_Props;
with Ricemath_Chem_Props.Constantinou_Gani;
with Ricemath_Chem_Props.Density;
with Ricemath_Chem_Props.Dippr;
with Fixture_Reader;

package body Chem_Props_Suite is

   use AUnit.Assertions;
   use Ricemath_Chem_Props;

   package Float_Constants is new Ricemath_Chem_Props.Real_Constants (Float);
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

   procedure Test_Invalid_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Ricemath_Chem_Props.Error :=
        Ricemath_Chem_Props.Invalid ("t", "must be finite");
   begin
      Assert
        (Ricemath_Chem_Props.Message (E) = "invalid input t: must be finite",
         "wrong text: " & Ricemath_Chem_Props.Message (E));
   end Test_Invalid_Text;

   procedure Test_No_Value_Text (T : in out AUnit.Test_Cases.Test_Case'Class)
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
        (Long_Float (Ricemath_Chem_Props.Inchikey_Len), 27.0, "Inchikey_Len");
      Same (Long_Float (Long_Constants.Gas_Constant), Rust_R, "Long_Float R");
      --  A static Ada conversion can keep extra precision. Round to Float.
      Same
        (Long_Float (Float_Constants.Gas_Constant),
         Long_Float (Float'Machine (Float (Rust_R))),
         "Float R");
      Assert
        (Ricemath_Chem_Props.Form'Pos (Ricemath_Chem_Props.Shomate) = 11,
         "Form has 12 values");
   end Test_Constants;

   --  Given generated rows, when replayed, then values and errors match.
   generic
      type Real is digits <>;
   procedure Replay_Models (Path : String);

   procedure Replay_Models (Path : String) is
      package Cg is new Ricemath_Chem_Props.Constantinou_Gani (Real);
      package Dn is new Ricemath_Chem_Props.Density (Real);
      package Dp is new Ricemath_Chem_Props.Dippr (Real);
      use Fixture_Reader;
      use String_Vectors;
      Cases    : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows     : constant Table := Read (Path);
      Count    : Natural := 0;
      type Row_Counts is array (1 .. 16) of Natural;
      Counts   : Row_Counts := [others => 0];
      Expected : constant Row_Counts :=
        [9, 6, 5, 8, 8, 9, 25, 29, 26, 16, 16, 15, 11, 18, 19, 17];
      Names    : constant String_Vectors.Vector :=
        String_Vectors.To_Vector ("cg_tc", 1)
        & "cg_pc"
        & "cg_vc"
        & "cg_tb"
        & "cg_tm"
        & "cg_omega"
        & "rackett_volume"
        & "rackett_volume_ref"
        & "costald_volume"
        & "dippr_100"
        & "dippr_101"
        & "dippr_102"
        & "dippr_104"
        & "dippr_105"
        & "dippr_106"
        & "dippr_107";
      function Field (Id, Name : String) return Float_Array is
      begin
         for Row of Cases.Rows loop
            if Row (1) = Id and then Row (2) = Name then
               return To_List (Row (3));
            end if;
         end loop;
         return [1 .. 0 => 0.0];
      end Field;
      function One (Id, Name : String) return Real
      is (Real (Field (Id, Name) (1)));
      function Evaluate
        (Key, Id : String; T : Real; X : String)
         return Ricemath_Chem_Props.Numeric_Result
      is
         function Pack (R : Cg.N.Result) return Numeric_Result
         is (Cg.N.Pack (R));
         function Pack (R : Dn.N.Result) return Numeric_Result
         is (Dn.N.Pack (R));
         function Pack (R : Dp.N.Result) return Numeric_Result
         is (Dp.N.Pack (R));
         C : Dp.Coefficients (1 .. 5) := [others => 0.0];
      begin
         if Key (Key'First .. Key'First + 2) = "cg_" then
            declare
               S : constant Real := Real (To_List (X) (1));
            begin
               if Key = "cg_tc" then
                  return Pack (Cg.Cg_Tc (S));
               elsif Key = "cg_pc" then
                  return Pack (Cg.Cg_Pc (S));
               elsif Key = "cg_vc" then
                  return Pack (Cg.Cg_Vc (S));
               elsif Key = "cg_tb" then
                  return Pack (Cg.Cg_Tb (S));
               elsif Key = "cg_tm" then
                  return Pack (Cg.Cg_Tm (S));
               else
                  return Pack (Cg.Cg_Omega (S));
               end if;
            end;
         elsif Key = "rackett_volume" then
            return
              Pack
                (Dn.Rackett_Volume
                   (One (Id, "tc"), One (Id, "pc"), One (Id, "zra"), T));
         elsif Key = "rackett_volume_ref" then
            return
              Pack
                (Dn.Rackett_Volume_Ref
                   (One (Id, "tc"),
                    One (Id, "zra"),
                    One (Id, "t_ref"),
                    One (Id, "v_ref"),
                    T));
         elsif Key = "costald_volume" then
            return
              Pack
                (Dn.Costald_Volume
                   (One (Id, "tc"), One (Id, "v_star"), One (Id, "omega"), T));
         end if;
         declare
            Values : constant Float_Array := Field (Id, "c");
         begin
            for I in Values'Range loop
               C (I) := Real (Values (I));
            end loop;
         end;
         if Key = "dippr_100" then
            return Pack (Dp.Dippr_100 (C, T));
         elsif Key = "dippr_101" then
            return Pack (Dp.Dippr_101 (C, T));
         elsif Key = "dippr_102" then
            return Pack (Dp.Dippr_102 (C (1 .. 4), T));
         elsif Key = "dippr_104" then
            return Pack (Dp.Dippr_104 (C, T));
         elsif Key = "dippr_105" then
            return Pack (Dp.Dippr_105 (C (1 .. 4), T));
         elsif Key = "dippr_106" then
            return Pack (Dp.Dippr_106 (C, One (Id, "tc"), T));
         else
            return Pack (Dp.Dippr_107 (C, T));
         end if;
      end Evaluate;
   begin
      for Row of Rows.Rows loop
         for I in Counts'Range loop
            if Row.Element (1) = Names.Element (I) then
               declare
                  T          : constant Real :=
                    (if Is_Absent (Row (3))
                     then 1.0
                     else Real (To_Float (Row (3))));
                  R          : constant Numeric_Result :=
                    Evaluate (Row (1), Row (2), T, Row (4));
                  E          : constant String := Row (6);
                  Label_Text : constant String :=
                    Path & " " & Row (1) & " case " & Row (2);
               begin
                  Count := Count + 1;
                  Counts (I) := Counts (I) + 1;
                  if E = "-" then
                     Assert (R.Ok, Label_Text & " unexpected error");
                     Assert
                       (abs (R.Item - To_Float (Row (7)))
                        <= To_Float (Row (9))
                           * Long_Float (Real'Model_Epsilon)
                           * To_Float (Row (8)),
                        Label_Text & " tolerance");
                  elsif E = "NoValue" then
                     Assert (not R.Ok and then R.Kind = No_Value, Label_Text);
                  else
                     Assert
                       (not R.Ok
                        and then R.Kind = Invalid_Input
                        and then R.Err.Name = E (E'First + 13 .. E'Last),
                        Label_Text & " error name");
                  end if;
               end;
            end if;
         end loop;
      end loop;
      Assert (Counts = Expected and Count > 0, "all fixture rows replayed");
   end Replay_Models;

   procedure Test_Models (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Single is new Replay_Models (Float);
      procedure Double is new Replay_Models (Long_Float);
   begin
      Single ("tests/fixtures/values_f32.tsv");
      Double ("tests/fixtures/values.tsv");
   end Test_Models;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Models'Access, "CG, density, DIPPR fixture replay");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Test_Invalid_Text'Access, "InvalidInput text equals Rust");
      Register_Routine
        (T, Test_No_Value_Text'Access, "NoValue text equals Rust");
      Register_Routine
        (T, Test_Constants'Access, "Constants equal Rust, both float types");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Chem_Props");
   end Name;

end Chem_Props_Suite;
