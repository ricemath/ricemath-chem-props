with Ada.Characters.Handling;
with Ada.Environment_Variables;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Chem_Props;
with Ricemath_Chem_Props.Constantinou_Gani;
with Ricemath_Chem_Props.Density;
with Ricemath_Chem_Props.Dippr;
with Ricemath_Chem_Props.Groups;
with Ricemath_Chem_Props.Joback;
with Ricemath_Chem_Props.Lydersen;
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

   type Model is
     (cg_tc,
      cg_pc,
      cg_vc,
      cg_tb,
      cg_tm,
      cg_omega,
      rackett_volume,
      rackett_volume_ref,
      costald_volume,
      dippr_100,
      dippr_101,
      dippr_102,
      dippr_104,
      dippr_105,
      dippr_106,
      dippr_107,
      group_sum,
      joback_tb,
      joback_tm,
      joback_tc,
      joback_pc,
      joback_vc,
      joback_hf,
      joback_gf,
      joback_hvap,
      joback_hfus,
      joback_cp,
      joback_viscosity,
      lydersen_tc,
      lydersen_pc,
      lydersen_vc);
   --  Given generated rows, when replayed, then values and errors match.
   generic
      type Real is digits <>;
   package Model_Tests is
      function Evaluate
        (Index : Model; Id : String; T : Real; X : String)
         return Numeric_Result;
      procedure Replay
        (Path : String;
         Wide :
           access function
             (Index : Model; Id : String; T : Long_Float; X : String)
              return Numeric_Result := null);
   end Model_Tests;

   package body Model_Tests is
      package Cg is new Ricemath_Chem_Props.Constantinou_Gani (Real);
      package Dn is new Ricemath_Chem_Props.Density (Real);
      package Dp is new Ricemath_Chem_Props.Dippr (Real);
      package Gr is new Ricemath_Chem_Props.Groups (Real);
      package Jb is new Ricemath_Chem_Props.Joback (Real);
      package Ly is new Ricemath_Chem_Props.Lydersen (Real);
      use Fixture_Reader;
      Cases           : constant Table := Read ("tests/fixtures/cases.tsv");
      type Row_Counts is array (Model) of Natural;
      Counts          : Row_Counts := [others => 0];
      Expected        : constant Row_Counts :=
        [cg_tc | cg_omega | joback_tb | joback_tm | joback_vc => 9,
         cg_pc                                                => 6,
         cg_vc                                                => 5,
         cg_tb | cg_tm | joback_hf .. joback_hfus             => 8,
         rackett_volume                                       => 25,
         rackett_volume_ref                                   => 29,
         costald_volume                                       => 26,
         dippr_100 | dippr_101                                => 16,
         dippr_102 | group_sum | joback_viscosity             => 15,
         dippr_104 | lydersen_tc                              => 11,
         dippr_105                                            => 18,
         dippr_106                                            => 19,
         dippr_107                                            => 17,
         joback_tc | joback_cp                                => 12,
         joback_pc | lydersen_pc                              => 10,
         lydersen_vc                                          => 7];
      subtype Group_Model is Model range group_sum .. lydersen_vc;
      type Error_Counts is array (Group_Model) of Natural;
      Errors          : Error_Counts := [others => 0];
      Expected_Errors : constant Error_Counts :=
        [group_sum                                         =>
           7 + Boolean'Pos (Real'Digits = Float'Digits),
         joback_tb | joback_tm | joback_vc | lydersen_vc   => 3,
         joback_tc                                         => 7,
         joback_pc | joback_cp | lydersen_tc | lydersen_pc => 6,
         joback_hf | joback_gf | joback_hfus               => 2,
         joback_hvap                                       => 4,
         joback_viscosity                                  =>
           10 + Boolean'Pos (Real'Digits = Float'Digits)];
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
        (Index : Model; Id : String; T : Real; X : String)
         return Numeric_Result
      is
         function P (R : Cg.N.Result) return Numeric_Result
         is (Cg.N.Pack (R));
         function P (R : Dn.N.Result) return Numeric_Result
         is (Dn.N.Pack (R));
         function P (R : Dp.N.Result) return Numeric_Result
         is (Dp.N.Pack (R));
         function Convert (A : Float_Array) return Gr.Contributions
         is ([for V of A => Real'Machine (Real (V))]);
         A      : constant Gr.Contributions := Convert (To_List (X));
         Sums   : constant Gr.Contributions := Convert (Field (Id, "sums"));
         function P (R : Gr.Result) return Numeric_Result
         is (Gr.N.Pack (R));
         function P (R : Jb.Result) return Numeric_Result
         is (Jb.N.Pack (R));
         function P (R : Ly.Result) return Numeric_Result
         is (Ly.N.Pack (R));
         function V (Name : String) return Real
         is (Real (Field (Id, Name) (1)));
         Values : constant Float_Array := Field (Id, "c");
         C      : constant Dp.Coefficients :=
           [for I in Values'Range => Real (Values (I))];
         S      : constant Real :=
           (if Index <= cg_omega then Real (To_List (X) (1)) else 0.0);
      begin
         return
           (case Index is
              when cg_tc              => P (Cg.Cg_Tc (S)),
              when cg_pc              => P (Cg.Cg_Pc (S)),
              when cg_vc              => P (Cg.Cg_Vc (S)),
              when cg_tb              => P (Cg.Cg_Tb (S)),
              when cg_tm              => P (Cg.Cg_Tm (S)),
              when cg_omega           => P (Cg.Cg_Omega (S)),
              when rackett_volume     =>
                P (Dn.Rackett_Volume (V ("tc"), V ("pc"), V ("zra"), T)),
              when rackett_volume_ref =>
                P
                  (Dn.Rackett_Volume_Ref
                     (V ("tc"), V ("zra"), V ("t_ref"), V ("v_ref"), T)),
              when costald_volume     =>
                P (Dn.Costald_Volume (V ("tc"), V ("v_star"), V ("omega"), T)),
              when dippr_100          => P (Dp.Dippr_100 (C, T)),
              when dippr_101          => P (Dp.Dippr_101 (C, T)),
              when dippr_102          => P (Dp.Dippr_102 (C (1 .. 4), T)),
              when dippr_104          => P (Dp.Dippr_104 (C, T)),
              when dippr_105          => P (Dp.Dippr_105 (C (1 .. 4), T)),
              when dippr_106          => P (Dp.Dippr_106 (C, V ("tc"), T)),
              when dippr_107          => P (Dp.Dippr_107 (C, T)),
              when group_sum          =>
                P
                  (Gr.Group_Sum
                     (Convert (Field (Id, "counts")),
                      Convert (Field (Id, "values")))),

              when joback_tb          => P (Jb.Joback_Tb (A (1))),

              when joback_tm          => P (Jb.Joback_Tm (A (1))),

              when joback_tc          => P (Jb.Joback_Tc (A (1), A (2))),

              when joback_pc          => P (Jb.Joback_Pc (A (1), A (2))),

              when joback_vc          => P (Jb.Joback_Vc (A (1))),

              when joback_hf          => P (Jb.Joback_Hf (A (1))),

              when joback_gf          => P (Jb.Joback_Gf (A (1))),

              when joback_hvap        => P (Jb.Joback_Hvap (A (1))),

              when joback_hfus        => P (Jb.Joback_Hfus (A (1))),

              when joback_cp          =>
                P (Jb.Joback_Cp ([Sums (1), Sums (2), Sums (3), Sums (4)], T)),

              when joback_viscosity   =>
                P
                  (Jb.Joback_Viscosity
                     (Real (Field (Id, "mw") (1)), [Sums (1), Sums (2)], T)),

              when lydersen_tc        => P (Ly.Lydersen_Tc (A (1), A (2))),

              when lydersen_pc        => P (Ly.Lydersen_Pc (A (1), A (2))),

              when lydersen_vc        => P (Ly.Lydersen_Vc (A (1))));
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
      procedure Correlations is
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
      end Correlations;
      procedure Invalid_Name (R : Numeric_Result; Name, Reason : String) is
      begin
         Assert
           (not R.Ok
            and then R.Kind = Invalid_Input
            and then R.Err.Name = Name
            and then R.Err.Reason = Reason,
            "group input error " & Name);
      end Invalid_Name;
      --  Given exact groups, when reordered or scaled, then sums agree.
      procedure Group_Properties is
         function P (R : Gr.Result) return Numeric_Result
         is (Gr.N.Pack (R));
         Nan : constant Real := Real (To_Float ("nan"));
         Big : constant Real := Real'Machine (Real (Long_Float'(3.0e38)));
         S   : constant Real :=
           Gr.Group_Sum ([2.0, 1.0, 3.0], [0.25, -0.125, 0.5]).Item;
      begin
         Assert (S = 1.875, "group sum");
         Assert
           (Gr.Group_Sum ([3.0, 2.0, 1.0], [0.5, 0.25, -0.125]).Item = S,
            "permuted groups");
         Assert
           (Gr.Group_Sum ([4.0, 2.0, 6.0], [0.25, -0.125, 0.5]).Item = 2.0 * S,
            "scaled groups");
         Assert (Gr.Group_Sum ([], []).Item = 0.0, "empty groups");
         Assert
           (Gr.Group_Sum
              (Gr.Contributions'(5 => 2.0, 6 => 1.0),
               Gr.Contributions'(8 => 0.25, 9 => -0.125))
              .Item
            = 0.375,
            "independent array bounds");
         Invalid_Name
           (P (Gr.Group_Sum ([1.0, -1.0], [1.0])),
            "counts",
            "must be finite and at least 0");
         Invalid_Name
           (P (Gr.Group_Sum ([1.0, 1.0], [1.0])),
            "values",
            "must have the length of counts");
         Invalid_Name
           (P (Gr.Group_Sum ([1.0], [Nan])), "values", "must be finite");
         if Real'Digits = Float'Digits then
            Assert
              (not Gr.Group_Sum ([1.0, 1.0], [Big, Big]).Ok,
               "f32 intermediate overflow");
            Assert
              (Gr.Group_Sum
                 ([1.0, 1.0, 1.0], [16_777_216.0, 1.0, -16_777_216.0])
                 .Item
               = 0.0,
               "each f32 addition rounds");
            Assert
              (Gr.Group_Sum ([4097.0, 1.0], [4097.0, -16_785_408.0]).Item
               = 0.0,
               "each f32 product rounds");
         end if;
      end Group_Properties;
      --  Given bad inputs, when estimates run, then the first input is named.
      procedure Estimate_Errors is
         Nan : constant Real := Real (To_Float ("nan"));
         function P (R : Jb.Result) return Numeric_Result
         is (Jb.N.Pack (R));
         function P (R : Ly.Result) return Numeric_Result
         is (Ly.N.Pack (R));
      begin
         Invalid_Name
           (P (Jb.Joback_Tc (0.0, Nan)),
            "tb",
            "must be finite and greater than 0");
         Invalid_Name
           (P (Jb.Joback_Pc (0.0, Nan)),
            "atoms",
            "must be finite and greater than 0");
         Invalid_Name
           (P (Jb.Joback_Cp ([others => Nan], 0.0)), "sums", "must be finite");
         Invalid_Name
           (P (Jb.Joback_Viscosity (0.0, [Nan, Nan], 0.0)),
            "mw",
            "must be finite and greater than 0");
         Invalid_Name
           (P (Jb.Joback_Viscosity (80.0, [Nan, Nan], 0.0)),
            "sums",
            "must be finite");
         Invalid_Name (P (Jb.Joback_Viscosity (80.0, [0.0, 0.0], 0.0)), "t");
         Invalid_Name
           (P (Ly.Lydersen_Tc (0.0, Nan)),
            "tb",
            "must be finite and greater than 0");
         Invalid_Name
           (P (Ly.Lydersen_Pc (-1.0, Nan)),
            "mw",
            "must be finite and greater than 0");
      end Estimate_Errors;
      --  Given invented inputs, when estimates run, then Rust properties hold.
      procedure Estimate_Properties is
         Base    : constant Jb.Heat_Sums := [40.0, 0.1, 0.001, 0.000_001];
         Delta_S : constant Jb.Heat_Sums := [2.0, 0.02, 0.000_2, 0.000_000_2];
         Shifted : constant Jb.Heat_Sums :=
           [for I in Base'Range => Base (I) + Delta_S (I)];
      begin
         for S of Samples'[-0.1, 0.0, 0.125, 0.5, 1.0] loop
            Near
              (Jb.Joback_Tc (345.0, S).Item,
               345.0
               / (Real (Long_Float'(0.584))
                  + S * (Real (Long_Float'(0.965)) - S)),
               8.0);
         end loop;
         for S of Samples'[-100.0, -10.0, 0.0, 100.0] loop
            Near
              (Jb.Joback_Hf (S).Item - Jb.Joback_Gf (S).Item, 14_410.0, 16.0);
         end loop;
         Assert
           (Jb.Joback_Tb (Gr.Group_Sum ([2.0, 1.0], [12.0, 3.0]).Item).Item
            = 225.0,
            "group sum feeds estimate");
         for T of Samples'[1.0, 250.0, 500.0] loop
            Near
              (Jb.Joback_Cp (Shifted, T).Item - Jb.Joback_Cp (Base, T).Item,
               Delta_S (1)
               + Delta_S (2) * T
               + Delta_S (3) * T * T
               + Delta_S (4) * T * T * T,
               32.0);
         end loop;
         for S of Samples'[-0.1, 0.0, 0.25, 0.75] loop
            Assert
              (Ly.Lydersen_Tc (600.0, S).Item
               = 2.0 * Ly.Lydersen_Tc (300.0, S).Item,
               "tc scaling");
            Assert
              (Ly.Lydersen_Pc (100.0, S).Item
               = 2.0 * Ly.Lydersen_Pc (50.0, S).Item,
               "pc scaling");
         end loop;
      end Estimate_Properties;
      procedure Invalid_Name (R : Dn.Result; Name : String) is
      begin
         Assert
           (not R.Ok
            and then R.Err.Kind = Invalid_Input
            and then R.Err.Name = Name,
            "input check order: " & Name);
      end Invalid_Name;
      procedure Volumes is
         function Rv (Tc, Pc, Zra, T : Real) return Dn.Result
         renames Dn.Rackett_Volume;
         function Rr (Tc, Zra, T_Ref, V_Ref, T : Real) return Dn.Result
         renames Dn.Rackett_Volume_Ref;
         function Cv (Tc, V_Star, Omega, T : Real) return Dn.Result
         renames Dn.Costald_Volume;
         Temps                 : constant Samples :=
           [80.0, 160.0, 320.0, 480.0, 639.0, 640.0];
         V                     : constant Real :=
           Rv (640.0, 3.2e6, 0.27, 320.0).Item;
         Last_Direct, Last_Ref : Real := 0.0;
      begin
         for T of Temps loop
            declare
               A : constant Real := Rv (640.0, 3.2e6, 0.27, T).Item;
               B : constant Real := Rr (640.0, 0.27, 320.0, V, T).Item;
            begin
               Near (B, A);
               Assert (A > Last_Direct and B > Last_Ref, "volumes rise");
               Last_Direct := A;
               Last_Ref := B;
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
      end Volumes;
      --  Given fixture inputs, when evaluated, then values and errors match.
      procedure Replay
        (Path : String;
         Wide :
           access function
             (Index : Model; Id : String; T : Long_Float; X : String)
              return Numeric_Result := null)
      is
         Rows : constant Table := Read (Path);
      begin
         Correlations;
         Volumes;
         Group_Properties;
         Estimate_Errors;
         Estimate_Properties;
         for Row of Rows.Rows loop
            for I in Counts'Range loop
               if Row.Element (1) = Ada.Characters.Handling.To_Lower (I'Image)
               then
                  declare
                     T     : constant Real :=
                       (if Is_Absent (Row (3))
                        then 1.0
                        else Real (To_Float (Row (3))));
                     R     : constant Numeric_Result :=
                       Evaluate (I, Row (2), T, Row (4));
                     E     : constant String := Row (6);
                     Label : constant String :=
                       Path & " " & Row (1) & " case " & Row (2);
                  begin
                     Counts (I) := Counts (I) + 1;
                     if I in Group_Model and then E /= "-" then
                        Errors (I) := Errors (I) + 1;
                     end if;
                     if E = "-" then
                        Assert (R.Ok, Label & " unexpected error");
                        if Wide /= null and then I /= group_sum then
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
                                 Label & " rounded f64");
                           end;
                        end if;
                        Assert
                          (abs (R.Item - To_Float (Row (7)))
                           <= To_Float (Row (9))
                              * Long_Float (Real'Model_Epsilon)
                              * To_Float (Row (8)),
                           Label & " tolerance");
                     elsif E = "NoValue" then
                        Assert (not R.Ok and then R.Kind = No_Value, Label);
                     else
                        Assert
                          (not R.Ok
                           and then R.Kind = Invalid_Input
                           and then R.Err.Name = E (E'First + 13 .. E'Last),
                           Label & " error name");
                     end if;
                  end;
               end if;
            end loop;
         end loop;
         Assert (Counts = Expected, "all fixture rows replayed");
         Assert
           (Errors = Expected_Errors,
            "all estimate and group errors replayed");
      end Replay;
   end Model_Tests;

   --  Given f32 inputs, when estimated, then f64 rounds once to f32.
   procedure Test_Estimate_Rounding
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package Jf is new Ricemath_Chem_Props.Joback (Float);
      package Jd is new Ricemath_Chem_Props.Joback (Long_Float);
      package Lf is new Ricemath_Chem_Props.Lydersen (Float);
      package Ld is new Ricemath_Chem_Props.Lydersen (Long_Float);
      type Samples is array (Positive range <>) of Float;
      procedure Same (A : Float; B : Long_Float) is
      begin
         Assert (A = Float'Machine (Float (B)), "estimate rounds f64 once");
      end Same;
      Cp : constant Jf.Heat_Sums := [40.1, 0.125, 0.001, 0.000_001];
      V  : constant Jf.Viscosity_Sums := [650.1, 1.25];
   begin
      for S of Samples'[0.125, 0.25, 0.375] loop
         declare
            W : constant Long_Float := Long_Float (S);
         begin
            Same (Jf.Joback_Tb (S).Item, Jd.Joback_Tb (W).Item);
            Same (Jf.Joback_Tm (S).Item, Jd.Joback_Tm (W).Item);
            Same (Jf.Joback_Tc (345.0, S).Item, Jd.Joback_Tc (345.0, W).Item);
            Same (Jf.Joback_Pc (12.0, S).Item, Jd.Joback_Pc (12.0, W).Item);
            Same (Jf.Joback_Vc (S).Item, Jd.Joback_Vc (W).Item);
            Same (Jf.Joback_Hf (S).Item, Jd.Joback_Hf (W).Item);
            Same (Jf.Joback_Gf (S).Item, Jd.Joback_Gf (W).Item);
            Same (Jf.Joback_Hvap (S).Item, Jd.Joback_Hvap (W).Item);
            Same (Jf.Joback_Hfus (S).Item, Jd.Joback_Hfus (W).Item);
         end;
      end loop;
      for Temp of Samples'[100.5, 300.25, 500.0] loop
         Same
           (Jf.Joback_Cp (Cp, Temp).Item,
            Jd.Joback_Cp ([for S of Cp => Long_Float (S)], Long_Float (Temp))
              .Item);
         Same
           (Jf.Joback_Viscosity (80.5, V, Temp).Item,
            Jd.Joback_Viscosity
              (80.5, [for S of V => Long_Float (S)], Long_Float (Temp))
              .Item);
      end loop;
      for S of Samples'[-0.1, 0.0, 0.2, 0.75] loop
         declare
            W : constant Long_Float := Long_Float (S);
         begin
            Same
              (Lf.Lydersen_Tc (301.25, S).Item,
               Ld.Lydersen_Tc (301.25, W).Item);
            Same
              (Lf.Lydersen_Pc (50.5, S).Item, Ld.Lydersen_Pc (50.5, W).Item);
            Same (Lf.Lydersen_Vc (S).Item, Ld.Lydersen_Vc (W).Item);
         end;
      end loop;
   end Test_Estimate_Rounding;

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
        (T, Test_Models'Access, "Correlation fixture replay, both precisions");
      Register_Routine
        (T, Test_Estimate_Rounding'Access, "Estimates round f64 once to f32");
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
