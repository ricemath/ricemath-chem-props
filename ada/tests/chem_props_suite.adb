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
   package Model_Tests is
      function Evaluate
        (Index : Positive; Id : String; T : Real; X : String)
         return Numeric_Result;
      procedure Replay
        (Path : String;
         Wide :
           access function
             (Index : Positive; Id : String; T : Long_Float; X : String)
              return Numeric_Result := null);
   end Model_Tests;

   package body Model_Tests is
      package Cg is new Ricemath_Chem_Props.Constantinou_Gani (Real);
      package Dn is new Ricemath_Chem_Props.Density (Real);
      package Dp is new Ricemath_Chem_Props.Dippr (Real);
      use Fixture_Reader;
      use String_Vectors;
      Cases    : constant Table := Read ("tests/fixtures/cases.tsv");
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
      function Evaluate
        (Index : Positive; Id : String; T : Real; X : String)
         return Numeric_Result
      is
         function P (R : Cg.N.Result) return Numeric_Result
         is (Cg.N.Pack (R));
         function P (R : Dn.N.Result) return Numeric_Result
         is (Dn.N.Pack (R));
         function P (R : Dp.N.Result) return Numeric_Result
         is (Dp.N.Pack (R));
         function V (Name : String) return Real
         is (Real (Field (Id, Name) (1)));
         C : Dp.Coefficients_5 := [others => 0.0];
         S : Real := 0.0;
      begin
         if Index <= 6 then
            S := Real (To_List (X) (1));
         elsif Index >= 10 then
            declare
               Values : constant Float_Array := Field (Id, "c");
            begin
               for I in Values'Range loop
                  C (I) := Real (Values (I));
               end loop;
            end;
         end if;
         return
           (case Index is
              when 1      => P (Cg.Cg_Tc (S)),
              when 2      => P (Cg.Cg_Pc (S)),
              when 3      => P (Cg.Cg_Vc (S)),
              when 4      => P (Cg.Cg_Tb (S)),
              when 5      => P (Cg.Cg_Tm (S)),
              when 6      => P (Cg.Cg_Omega (S)),
              when 7      =>
                P (Dn.Rackett_Volume (V ("tc"), V ("pc"), V ("zra"), T)),
              when 8      =>
                P
                  (Dn.Rackett_Volume_Ref
                     (V ("tc"), V ("zra"), V ("t_ref"), V ("v_ref"), T)),
              when 9      =>
                P (Dn.Costald_Volume (V ("tc"), V ("v_star"), V ("omega"), T)),
              when 10     => P (Dp.Dippr_100 (C, T)),
              when 11     => P (Dp.Dippr_101 (C, T)),
              when 12     => P (Dp.Dippr_102 (C (1 .. 4), T)),
              when 13     => P (Dp.Dippr_104 (C, T)),
              when 14     => P (Dp.Dippr_105 (C (1 .. 4), T)),
              when 15     => P (Dp.Dippr_106 (C, V ("tc"), T)),
              when others => P (Dp.Dippr_107 (C, T)));
      end Evaluate;
      type Samples is array (Positive range <>) of Real;
      procedure Near (A, B : Real; Factor : Long_Float := 16.0) is
      begin
         Assert
           (abs (Long_Float (A) - Long_Float (B))
            <= Factor * Long_Float (Real'Model_Epsilon) * abs (Long_Float (B)),
            "property tolerance");
      end Near;
      --  Given invented inputs, when evaluated, then Rust properties hold.
      procedure Correlation_Properties is
      begin
         Assert
           (Cg.Cg_Tc (1.0).Item = 0.0 and then not Cg.Cg_Tc (0.5).Ok,
            "log boundary");
         for S of Samples'[1.25, 2.0, 10.0, 100.0] loop
            Near
              (Cg.Cg_Tc (S).Item / Cg.Cg_Tb (S).Item,
               Real (Long_Float'(181.128 / 204.359)),
               4.0);
            Near
              (Cg.Cg_Tm (S).Item / Cg.Cg_Tb (S).Item,
               Real (Long_Float'(102.425 / 204.359)),
               4.0);
         end loop;
         for T of Samples'[1.0, 300.0, 640.0] loop
            Assert
              (Dp.Dippr_100 ([-3.0, 0.0, 0.0, 0.0, 0.0], T).Item = -3.0,
               "constant polynomial");
            Assert
              (Dp.Dippr_107 ([7.0, 0.0, 20.0, 0.0, 40.0], T).Item = 7.0,
               "constant hyperbolic form");
         end loop;
         Assert
           (Dp.Dippr_106 ([12.0, 0.5, 0.2, 0.1, 0.3], 640.0, 640.0).Item = 0.0,
            "critical endpoint");
         Near (Dp.Dippr_105 ([9.0, 1.5, 640.0, 0.4], 640.0).Item, 6.0, 2.0);
      end Correlation_Properties;
      procedure Invalid_Name (R : Dn.Result; Name : String) is
      begin
         Assert
           (not R.Ok
            and then R.Err.Kind = Invalid_Input
            and then R.Err.Name = Name,
            "input check order: " & Name);
      end Invalid_Name;
      procedure Density_Properties is
         function Rv (Tc, Pc, Zra, T : Real) return Dn.Result
         renames Dn.Rackett_Volume;
         function Rr (Tc, Zra, T_Ref, V_Ref, T : Real) return Dn.Result
         renames Dn.Rackett_Volume_Ref;
         function Cv (Tc, V_Star, Omega, T : Real) return Dn.Result
         renames Dn.Costald_Volume;
         Temps                       : constant Samples :=
           [80.0, 160.0, 320.0, 480.0, 639.0, 640.0];
         V                           : constant Real :=
           Rv (640.0, 3.2e6, 0.27, 320.0).Item;
         Last_Direct, Last_Reference : Real := 0.0;
      begin
         for T of Temps loop
            declare
               A : constant Real := Rv (640.0, 3.2e6, 0.27, T).Item;
               B : constant Real := Rr (640.0, 0.27, 320.0, V, T).Item;
            begin
               Near (B, A);
               Assert (A > Last_Direct and B > Last_Reference, "volumes rise");
               Last_Direct := A;
               Last_Reference := B;
            end;
         end loop;
         Assert
           (Rr (640.0, 0.27, 320.0, V, 320.0).Item = V, "reference identity");
         Assert (Rr (640.0, 0.27, 640.0, V, 640.0).Ok, "reference tc");
         for Tr of Samples'[0.25, 0.95, 0.2, 0.97] loop
            Assert
              (Cv (640.0, 0.00021, 0.18, 640.0 * Tr).Ok
               = (Tr = 0.25 or Tr = 0.95),
               "COSTALD endpoints");
         end loop;
         Invalid_Name (Rv (0.0, 0.0, 0.0, 0.0), "tc");
         Invalid_Name (Rv (640.0, 0.0, 0.0, 0.0), "pc");
         Invalid_Name (Rv (640.0, 3.2e6, 0.0, 0.0), "zra");
         Invalid_Name (Rv (640.0, 3.2e6, 0.27, 641.0), "t");
         Invalid_Name (Rr (0.0, 0.0, 0.0, 0.0, 0.0), "tc");
         Invalid_Name (Rr (640.0, 0.0, 0.0, 0.0, 0.0), "zra");
         Invalid_Name (Rr (640.0, 0.27, 641.0, 0.0, 0.0), "t_ref");
         Invalid_Name (Rr (640.0, 0.27, 320.0, 0.0, 0.0), "v_ref");
         Invalid_Name (Rr (640.0, 0.27, 320.0, V, 641.0), "t");
         Invalid_Name (Cv (0.0, 0.0, 0.0, 0.0), "tc");
         Invalid_Name (Cv (640.0, 0.0, 0.0, 0.0), "v_star");
         Invalid_Name
           (Cv (640.0, 0.00021, Real (To_Float ("nan")), 0.0), "omega");
         Invalid_Name (Cv (640.0, 0.00021, 0.18, 0.0), "t");
      end Density_Properties;
      --  Given fixture inputs, when evaluated, then values and errors match.
      procedure Replay
        (Path : String;
         Wide :
           access function
             (Index : Positive; Id : String; T : Long_Float; X : String)
              return Numeric_Result := null)
      is
         Rows : constant Table := Read (Path);
      begin
         Correlation_Properties;
         Density_Properties;
         for Row of Rows.Rows loop
            for I in Counts'Range loop
               if Row.Element (1) = Names.Element (I) then
                  declare
                     T          : constant Real :=
                       (if Is_Absent (Row (3))
                        then 1.0
                        else Real (To_Float (Row (3))));
                     R          : constant Numeric_Result :=
                       Evaluate (I, Row (2), T, Row (4));
                     E          : constant String := Row (6);
                     Label_Text : constant String :=
                       Path & " " & Row (1) & " case " & Row (2);
                  begin
                     Counts (I) := Counts (I) + 1;
                     if E = "-" then
                        Assert (R.Ok, Label_Text & " unexpected error");
                        if Wide /= null then
                           declare
                              W : constant Numeric_Result :=
                                Wide (I, Row (2), Long_Float (T), Row (4));
                           begin
                              Assert
                                (W.Ok
                                 and then Long_Float'Copy_Sign (1.0, R.Item)
                                          = Long_Float'Copy_Sign (1.0, W.Item)
                                 and then R.Item
                                          = Long_Float
                                              (Real'Machine (Real (W.Item))),
                                 Label_Text & " rounded f64");
                           end;
                        end if;
                        Assert
                          (abs (R.Item - To_Float (Row (7)))
                           <= To_Float (Row (9))
                              * Long_Float (Real'Model_Epsilon)
                              * To_Float (Row (8)),
                           Label_Text & " tolerance");
                     elsif E = "NoValue" then
                        Assert
                          (not R.Ok and then R.Kind = No_Value, Label_Text);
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
         Assert (Counts = Expected, "all fixture rows replayed");
      end Replay;
   end Model_Tests;

   procedure Test_Models (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Model_Tests (Float);
      package Double is new Model_Tests (Long_Float);
   begin
      Single.Replay ("tests/fixtures/values_f32.tsv", Double.Evaluate'Access);
      Double.Replay ("tests/fixtures/values.tsv");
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
