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
with Ricemath_Chem_Props.Nasa;
with Ricemath_Chem_Props.Transport;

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
      lydersen_vc,
      nasa7_cp_r,
      nasa7_h_rt,
      nasa7_s_r,
      nasa9_cp_r,
      nasa9_h_rt,
      nasa9_s_r,
      shomate_cp,
      shomate_enthalpy,
      shomate_entropy,
      letsou_stiel_viscosity,
      chapman_enskog_viscosity,
      sato_riedel_conductivity,
      eucken_conductivity,
      eucken_modified_conductivity);
   --  Given generated rows, when replayed, then values and errors match.
   generic
      type Real is digits <>;
      Narrow : Boolean := False;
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
      package Ns is new Ricemath_Chem_Props.Nasa (Real);
      package Tr is new Ricemath_Chem_Props.Transport (Real);
      use Fixture_Reader;
      Cases  : constant Table := Read ("tests/fixtures/cases.tsv");
      type Row_Counts is array (Model range <>) of Natural;
      subtype Estimate_Counts is Row_Counts (group_sum .. lydersen_vc);
      Counts : Row_Counts (Model) := [others => 0];
      function Field (Id, Name : String) return Float_Array is
      begin
         for Row of Cases.Rows loop
            if Row (1) = Id and then Row (2) = Name then
               return To_List (Row (3));
            end if;
         end loop;
         return [1 .. 0 => 0.0];
      end Field;
      function P (R : Cg.N.Result) return Numeric_Result
      is (Cg.N.Pack (R));
      function P (R : Dn.N.Result) return Numeric_Result
      is (Dn.N.Pack (R));
      function P (R : Dp.N.Result) return Numeric_Result
      is (Dp.N.Pack (R));
      function P (R : Gr.Result) return Numeric_Result
      is (Gr.N.Pack (R));
      function P (R : Jb.Result) return Numeric_Result
      is (Jb.N.Pack (R));
      function P (R : Ly.Result) return Numeric_Result
      is (Ly.N.Pack (R));
      function Additional
        (Index : Model; Id : String; T : Real; X : String)
         return Numeric_Result
      is
         function F (V : Long_Float) return Real
         is (if Narrow
             then Real (Float'Machine (Float (V)))
             else Real'Machine (Real (V)));
         function V (Name : String) return Real
         is (F (Field (Id, Name) (1)));
         Source : constant Float_Array :=
           Field (Id, (if Index <= nasa9_s_r then "a" else "c"));
         A      : constant Ns.Coefficients :=
           [for Entry_Value of Source => F (Entry_Value)];
         Args   : constant Float_Array := To_List (X);
         function P (R : Ns.Result) return Numeric_Result
         is (Ns.N.Pack (R));
         function P (R : Tr.Result) return Numeric_Result
         is (Tr.N.Pack (R));
      begin
         return
           (case Index is
              when nasa7_cp_r                   => P (Ns.Nasa7_Cp_R (A, T)),
              when nasa7_h_rt                   => P (Ns.Nasa7_H_Rt (A, T)),
              when nasa7_s_r                    => P (Ns.Nasa7_S_R (A, T)),
              when nasa9_cp_r                   => P (Ns.Nasa9_Cp_R (A, T)),
              when nasa9_h_rt                   => P (Ns.Nasa9_H_Rt (A, T)),
              when nasa9_s_r                    => P (Ns.Nasa9_S_R (A, T)),
              when shomate_cp                   => P (Ns.Shomate_Cp (A, T)),
              when shomate_enthalpy             =>
                P (Ns.Shomate_Enthalpy (A, T)),
              when shomate_entropy              =>
                P (Ns.Shomate_Entropy (A, T)),
              when letsou_stiel_viscosity       =>
                P
                  (Tr.Letsou_Stiel_Viscosity
                     (V ("tc"), V ("pc"), V ("omega"), V ("mw"), T)),
              when chapman_enskog_viscosity     =>
                P
                  (Tr.Chapman_Enskog_Viscosity
                     (V ("mw"), V ("sigma"), V ("eps_k"), T)),
              when sato_riedel_conductivity     =>
                P
                  (Tr.Sato_Riedel_Conductivity
                     (V ("tc"), V ("tb"), V ("mw"), T)),
              when eucken_conductivity          =>
                P
                  (Tr.Eucken_Conductivity
                     (V ("mw"), F (Args (1)), F (Args (2)))),
              when eucken_modified_conductivity =>
                P
                  (Tr.Eucken_Modified_Conductivity
                     (V ("mw"), F (Args (1)), F (Args (2)))),
              when others                       => raise Program_Error);
      end Additional;
      function Evaluate
        (Index : Model; Id : String; T : Real; X : String)
         return Numeric_Result
      is
         --  Round every input before the wide evaluation of the f32 replay.
         function F (V : Long_Float) return Real
         is (if Narrow
             then Real (Float'Machine (Float (V)))
             else Real'Machine (Real (V)));
         function Convert (A : Float_Array) return Gr.Contributions
         is ([for V of A => F (V)]);
         A      : constant Gr.Contributions := Convert (To_List (X));
         Sums   : constant Gr.Contributions := Convert (Field (Id, "sums"));
         function V (Name : String) return Real
         is (F (Field (Id, Name) (1)));
         Values : constant Float_Array := Field (Id, "c");
         C      : constant Dp.Coefficients :=
           [for I in Values'Range => F (Values (I))];
         S      : constant Real :=
           (if Index <= cg_omega then F (To_List (X) (1)) else 0.0);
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
                P (Jb.Joback_Viscosity (V ("mw"), [Sums (1), Sums (2)], T)),
              when lydersen_tc        => P (Ly.Lydersen_Tc (A (1), A (2))),
              when lydersen_pc        => P (Ly.Lydersen_Pc (A (1), A (2))),
              when lydersen_vc        => P (Ly.Lydersen_Vc (A (1))),
              when others             => Additional (Index, Id, T, X));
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
      procedure Invalid_Name
        (R      : Numeric_Result;
         Name   : String;
         Reason : String := "must be finite and greater than 0") is
      begin
         Assert
           (not R.Ok
            and then R.Kind = Invalid_Input
            and then R.Err.Name = Name
            and then R.Err.Reason = Reason,
            "input error " & Name);
      end Invalid_Name;
      procedure Equal (A, B : Real) is
      begin
         Assert (A = B, "exact property");
      end Equal;
      procedure Group_Properties is
         Nan : constant Real := Real (To_Float ("nan"));
         S   : constant Real :=
           Gr.Group_Sum ([2.0, 1.0, 3.0], [0.25, -0.125, 0.5]).Item;
      begin
         Equal (S, 1.875);
         Equal (Gr.Group_Sum ([3.0, 2.0, 1.0], [0.5, 0.25, -0.125]).Item, S);
         Equal
           (Gr.Group_Sum ([4.0, 2.0, 6.0], [0.25, -0.125, 0.5]).Item, 2.0 * S);
         Equal (Gr.Group_Sum ([], []).Item, 0.0);
         Equal
           (Gr.Group_Sum ([5 => 2.0, 6 => 1.0], [8 => 0.25, 9 => -0.125]).Item,
            0.375);
         Invalid_Name
           (P (Gr.Group_Sum ([1.0, -1.0], [1.0])),
            "counts",
            "must be finite and at least 0");
         Invalid_Name
           (P (Gr.Group_Sum ([1.0, 1.0], [1.0])),
            "values",
            "must have the length of counts");
         if Real'Digits = Float'Digits then
            Equal
              (Gr.Group_Sum
                 ([1.0, 1.0, 1.0], [16_777_216.0, 1.0, -16_777_216.0])
                 .Item,
               0.0);
            Equal
              (Gr.Group_Sum ([4097.0, 1.0], [4097.0, -16_785_408.0]).Item,
               0.0);
         end if;
         Invalid_Name (P (Jb.Joback_Tc (0.0, Nan)), "tb");
         Invalid_Name (P (Jb.Joback_Pc (0.0, Nan)), "atoms");
         Invalid_Name
           (P (Jb.Joback_Cp ([others => Nan], 0.0)), "sums", "must be finite");
         Invalid_Name (P (Jb.Joback_Viscosity (0.0, [Nan, Nan], 0.0)), "mw");
         Invalid_Name
           (P (Jb.Joback_Viscosity (80.0, [Nan, Nan], 0.0)),
            "sums",
            "must be finite");
         Invalid_Name (P (Jb.Joback_Viscosity (80.0, [0.0, 0.0], 0.0)), "t");
         Invalid_Name (P (Ly.Lydersen_Tc (0.0, Nan)), "tb");
         Invalid_Name (P (Ly.Lydersen_Pc (-1.0, Nan)), "mw");
      end Group_Properties;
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
         Equal
           (Jb.Joback_Tb (Gr.Group_Sum ([2.0, 1.0], [12.0, 3.0]).Item).Item,
            225.0);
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
            Equal
              (Ly.Lydersen_Tc (600.0, S).Item,
               2.0 * Ly.Lydersen_Tc (300.0, S).Item);
            Equal
              (Ly.Lydersen_Pc (100.0, S).Item,
               2.0 * Ly.Lydersen_Pc (50.0, S).Item);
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
      function Polynomial
        (Index : Model; A : Ns.Coefficients; T : Real) return Numeric_Result
      is
         function P (R : Ns.Result) return Numeric_Result
         is (Ns.N.Pack (R));
      begin
         return
           (case Index is
              when nasa7_cp_r       => P (Ns.Nasa7_Cp_R (A (1 .. 7), T)),
              when nasa7_h_rt       => P (Ns.Nasa7_H_Rt (A (1 .. 7), T)),
              when nasa7_s_r        => P (Ns.Nasa7_S_R (A (1 .. 7), T)),
              when nasa9_cp_r       => P (Ns.Nasa9_Cp_R (A, T)),
              when nasa9_h_rt       => P (Ns.Nasa9_H_Rt (A, T)),
              when nasa9_s_r        => P (Ns.Nasa9_S_R (A, T)),
              when shomate_cp       => P (Ns.Shomate_Cp (A (1 .. 8), T)),
              when shomate_enthalpy => P (Ns.Shomate_Enthalpy (A (1 .. 8), T)),
              when shomate_entropy  => P (Ns.Shomate_Entropy (A (1 .. 8), T)),
              when others           => raise Program_Error);
      end Polynomial;
      --  Given each bad coefficient and t, when checked, then the array wins.
      procedure Polynomial_Checks is
         A   : Ns.Coefficients_9 := [others => 0.0];
         Nan : constant Real := Real (To_Float ("nan"));
      begin
         for Index in nasa7_cp_r .. shomate_entropy loop
            for I in
              1
              .. (if Index <= nasa7_s_r
                  then 7
                  elsif Index <= nasa9_s_r
                  then 9
                  else 8)
            loop
               for Bad of
                 Samples'
                   [Nan, Real (To_Float ("inf")), Real (To_Float ("-inf"))]
               loop
                  A (I) := Bad;
                  Invalid_Name
                    (Polynomial (Index, A, 0.0),
                     (if Index <= nasa9_s_r then "a" else "c"),
                     "must be finite");
               end loop;
               A (I) := 0.0;
            end loop;
            for Bad of Samples'[0.0, -1.0, Nan, Real (To_Float ("inf"))] loop
               Invalid_Name (Polynomial (Index, A, Bad), "t");
            end loop;
         end loop;
      end Polynomial_Checks;
      --  Given extreme valid inputs, when evaluated, then errors remain values.
      procedure Polynomial_Extremes is
         Tiny : constant Real := Real'Adjacent (0.0, 1.0);
         R    : constant Numeric_Result :=
           Polynomial
             (nasa7_cp_r, Ns.Coefficients_9'[-3.0, others => 0.0], 1.0);
      begin
         Assert (R.Ok and then R.Item = -3.0, "signed polynomial");
         Assert (Ns.Nasa7_Cp_R ([others => 0.0], 1.0).Item = 0.0, "zero cp");
         declare
            Small : constant Ns.Result :=
              Ns.Nasa7_Cp_R ([Tiny, others => 0.0], 1.0);
            Large : constant Ns.Result :=
              Ns.Nasa7_Cp_R ([0.0, Real'Last, others => 0.0], 2.0);
         begin
            Assert
              (not Small.Ok and then Small.Kind = No_Value,
               "subnormal result");
            Assert
              (not Large.Ok and then Large.Kind = No_Value, "overflow result");
         end;
         if Real'Digits = Long_Float'Digits then
            declare
               Entropy : constant Ns.Result :=
                 Ns.Shomate_Entropy ([others => 0.0], Tiny);
            begin
               Assert
                 (not Entropy.Ok and then Entropy.Kind = No_Value,
                  "underflowed Shomate temperature");
            end;
         end if;
      end Polynomial_Extremes;
      --  Given invented coefficients, when h and s are differentiated, then cp agrees.
      procedure Derivatives is
         A7        : constant Ns.Coefficients_9 :=
           [2.5, 0.002, -3.0e-7, 4.0e-11, -2.0e-15, 17.0, -3.0, 0.0, 0.0];
         A9        : constant Ns.Coefficients_9 :=
           [125.0, -0.3, 2.5, 0.002, -3.0e-7, 4.0e-11, -2.0e-15, 17.0, -3.0];
         C         : constant Ns.Coefficients_9 :=
           [21.0, 3.0, -0.5, 0.2, 0.1, -7.0, 4.0, 2.0, 0.0];
         function Integral
           (Index : Model; A : Ns.Coefficients; T : Real) return Real
         is (Real (Polynomial (Index, A, T).Item)
             * (if Index = nasa7_h_rt or Index = nasa9_h_rt then T else 1.0));
         H         : constant Real := 0.001;
         Got, Want : Real;
      begin
         --  Rust uses a 0.001 K step and 1e-7 relative bound in f64.
         if Real'Digits /= Long_Float'Digits then
            return;
         end if;
         for T of Samples'[250.0, 700.0, 1800.0] loop
            for Index in nasa7_h_rt .. shomate_entropy loop
               if Index /= nasa9_cp_r and Index /= shomate_cp then
                  declare
                     A        : constant Ns.Coefficients :=
                       (if Index <= nasa7_s_r
                        then A7
                        elsif Index <= nasa9_s_r
                        then A9
                        else C);
                     Cp_Index : constant Model :=
                       (if Index <= nasa7_s_r
                        then nasa7_cp_r
                        elsif Index <= nasa9_s_r
                        then nasa9_cp_r
                        else shomate_cp);
                  begin
                     Got :=
                       (Integral (Index, A, T + H)
                        - Integral (Index, A, T - H))
                       / (2.0 * H);
                     Want := Real (Polynomial (Cp_Index, A, T).Item);
                     if Index = shomate_enthalpy then
                        Got := 1000.0 * Got;
                     elsif Index = nasa7_s_r
                       or Index = nasa9_s_r
                       or Index = shomate_entropy
                     then
                        Want := Want / T;
                     end if;
                     Assert
                       (abs (Got - Want) <= 1.0e-7 * abs Want,
                        "thermodynamic derivative " & Index'Image);
                  end;
               end if;
            end loop;
         end loop;
         for T of Samples'[1.0, 300.0, 2000.0] loop
            Got :=
              Ns.Nasa7_H_Rt ([3.0, 0.0, 0.0, 0.0, 0.0, -12.0, 7.0], T).Item
              * T;
            Assert (abs (Got - (3.0 * T - 12.0)) < 1.0e-10, "constant cp");
         end loop;
      end Derivatives;
      --  Given invented inputs, when mass or eta scales, then transport scales.
      procedure Transport_Properties is
         A, B : Real;
      begin
         for T of Samples'[20.0, 310.0, 9000.0] loop
            A := Tr.Chapman_Enskog_Viscosity (31.0, 4.2, 83.0, T).Item;
            B := Tr.Chapman_Enskog_Viscosity (124.0, 4.2, 83.0, T).Item;
            Near (B, 2.0 * A, 2.0);
         end loop;
         for Eta of Samples'[1.0e-6, 3.0e-5, 2.0e-4] loop
            A := Tr.Eucken_Conductivity (31.0, 24.0, Eta).Item;
            B := Tr.Eucken_Conductivity (31.0, 24.0, 2.0 * Eta).Item;
            Equal (B, 2.0 * A);
            A := Tr.Eucken_Modified_Conductivity (31.0, 24.0, Eta).Item;
            B := Tr.Eucken_Modified_Conductivity (31.0, 24.0, 2.0 * Eta).Item;
            Equal (B, 2.0 * A);
         end loop;
         for Tb of Samples'[1.0, 390.0, 599.999] loop
            A := Tr.Sato_Riedel_Conductivity (600.0, Tb, 81.0, Tb).Item;
            Near (A, Real (Long_Float'(1.11 / 9.0)), 4.0);
         end loop;
      end Transport_Properties;
      --  Given several bad inputs, when checked, then signature order selects the error.
      procedure Transport_Checks is
         Nan : constant Real := Real (To_Float ("nan"));
         function P (R : Tr.Result) return Numeric_Result
         is (Tr.N.Pack (R));
      begin
         Invalid_Name
           (P (Tr.Letsou_Stiel_Viscosity (0.0, 0.0, Nan, 0.0, 0.0)), "tc");
         Invalid_Name
           (P (Tr.Letsou_Stiel_Viscosity (600.0, 0.0, Nan, 0.0, 0.0)), "pc");
         Invalid_Name
           (P (Tr.Letsou_Stiel_Viscosity (600.0, 4.0e6, Nan, 0.0, 0.0)),
            "omega",
            "must be finite");
         Invalid_Name
           (P (Tr.Letsou_Stiel_Viscosity (600.0, 4.0e6, 0.31, 0.0, 0.0)),
            "mw");
         Invalid_Name
           (P (Tr.Letsou_Stiel_Viscosity (600.0, 4.0e6, 0.31, 81.0, 0.0)),
            "t");
         Invalid_Name
           (P (Tr.Chapman_Enskog_Viscosity (0.0, 0.0, 0.0, 0.0)), "mw");
         Invalid_Name
           (P (Tr.Chapman_Enskog_Viscosity (31.0, 0.0, 0.0, 0.0)), "sigma");
         Invalid_Name
           (P (Tr.Chapman_Enskog_Viscosity (31.0, 4.2, 0.0, 0.0)), "eps_k");
         Invalid_Name
           (P (Tr.Chapman_Enskog_Viscosity (31.0, 4.2, 83.0, 0.0)), "t");
         Invalid_Name
           (P (Tr.Sato_Riedel_Conductivity (600.0, 600.0, 0.0, 0.0)),
            "tb",
            "must be less than the critical temperature");
         Invalid_Name
           (P (Tr.Sato_Riedel_Conductivity (600.0, 390.0, 0.0, 601.0)), "mw");
         Invalid_Name
           (P (Tr.Sato_Riedel_Conductivity (600.0, 390.0, 81.0, 601.0)),
            "t",
            "must not exceed the critical temperature");
         Invalid_Name (P (Tr.Eucken_Conductivity (0.0, 0.0, 0.0)), "mw");
         Invalid_Name (P (Tr.Eucken_Conductivity (31.0, 0.0, 0.0)), "cv");
         Invalid_Name (P (Tr.Eucken_Conductivity (31.0, 24.0, 0.0)), "eta");
         Invalid_Name
           (P (Tr.Eucken_Modified_Conductivity (0.0, 0.0, 0.0)), "mw");
         Invalid_Name
           (P (Tr.Eucken_Modified_Conductivity (31.0, 0.0, 0.0)), "cv");
         Invalid_Name
           (P (Tr.Eucken_Modified_Conductivity (31.0, 24.0, 0.0)), "eta");
      end Transport_Checks;
      procedure Additional_Checks is
      begin
         Polynomial_Checks;
         Polynomial_Extremes;
         Derivatives;
         Transport_Properties;
         Transport_Checks;
         Assert
           (Counts (nasa7_cp_r .. eucken_modified_conductivity)
            = Row_Counts'
                (18, 18, 18, 13, 13, 13, 13, 13, 13, 27, 25, 23, 17, 17),
            "NASA and transport fixture row counts");
      end Additional_Checks;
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
         Assert
           (Counts (cg_tc .. dippr_107)
            = Row_Counts'
                (9, 6, 5, 8, 8, 9, 25, 29, 26, 16, 16, 15, 11, 18, 19, 17),
            "earlier fixture row counts");
         Assert
           (Counts (group_sum .. lydersen_vc)
            = Estimate_Counts'
                (15, 9, 9, 12, 10, 9, 8, 8, 8, 8, 12, 15, 11, 10, 7),
            "group and estimate fixture row counts");
         Additional_Checks;
      end Replay;
   end Model_Tests;

   procedure Test_Models (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Model_Tests (Float);
      package Double is new Model_Tests (Long_Float);
      package Rounded is new Model_Tests (Long_Float, Narrow => True);
   begin
      Single.Replay ("tests/fixtures/values_f32.tsv", Rounded.Evaluate'Access);
      Double.Replay ("tests/fixtures/values.tsv");
   end Test_Models;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Models'Access, "Correlation fixture replay, both precisions");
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
