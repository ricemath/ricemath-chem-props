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
      subtype NR is Numeric_Result;
      function Poly (Index : Model; A : Ns.Coefficients; T : Real) return NR is
         function P (R : Ns.Result) return NR
         is (Ns.N.Pack (R));
      begin
         return
           (case Index is
              when nasa7_cp_r       => P (Ns.Nasa7_Cp_R (A (1 .. 7), T)),
              when nasa7_h_rt       => P (Ns.Nasa7_H_Rt (A (1 .. 7), T)),
              when nasa7_s_r        => P (Ns.Nasa7_S_R (A (1 .. 7), T)),
              when nasa9_cp_r       => P (Ns.Nasa9_Cp_R (A (1 .. 9), T)),
              when nasa9_h_rt       => P (Ns.Nasa9_H_Rt (A (1 .. 9), T)),
              when nasa9_s_r        => P (Ns.Nasa9_S_R (A (1 .. 9), T)),
              when shomate_cp       => P (Ns.Shomate_Cp (A (1 .. 8), T)),
              when shomate_enthalpy => P (Ns.Shomate_Enthalpy (A (1 .. 8), T)),
              when shomate_entropy  => P (Ns.Shomate_Entropy (A (1 .. 8), T)),
              when others           => raise Program_Error);
      end Poly;
      function L (A, B, C, D, E : Real) return NR
      is (Tr.N.Pack (Tr.Letsou_Stiel_Viscosity (A, B, C, D, E)));
      function Ce (A, B, D, E : Real) return NR
      is (Tr.N.Pack (Tr.Chapman_Enskog_Viscosity (A, B, D, E)));
      function Sa (A, B, C, D : Real) return NR
      is (Tr.N.Pack (Tr.Sato_Riedel_Conductivity (A, B, C, D)));
      function E (A, B, C : Real) return NR
      is (Tr.N.Pack (Tr.Eucken_Conductivity (A, B, C)));
      function M (A, B, C : Real) return NR
      is (Tr.N.Pack (Tr.Eucken_Modified_Conductivity (A, B, C)));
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
         function Extra
           (Index : Model; Id : String; T : Real; X : String) return NR
         is
            Source : constant Float_Array :=
              Field (Id, (if Index <= nasa9_s_r then "a" else "c"));
            A      : constant Ns.Coefficients := [for V of Source => F (V)];
            Args   : constant Float_Array := To_List (X);
         begin
            return
              (case Index is
                 when nasa7_cp_r .. shomate_entropy => Poly (Index, A, T),
                 when letsou_stiel_viscosity        =>
                   L (V ("tc"), V ("pc"), V ("omega"), V ("mw"), T),
                 when chapman_enskog_viscosity      =>
                   Ce (V ("mw"), V ("sigma"), V ("eps_k"), T),
                 when sato_riedel_conductivity      =>
                   Sa (V ("tc"), V ("tb"), V ("mw"), T),
                 when eucken_conductivity           =>
                   E (V ("mw"), F (Args (1)), F (Args (2))),
                 when others                        =>
                   M (V ("mw"), F (Args (1)), F (Args (2))));
         end Extra;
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
              when joback_tc          => P (J
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 18546 bytes)
