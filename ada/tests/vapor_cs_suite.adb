with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Chem_Props.Vapor_Cs;
with Ricemath_Chem_Props.Vaporization;

package body Vapor_Cs_Suite is

   use AUnit.Assertions;
   use Ricemath_Chem_Props;
   use Fixture_Reader;

   Names : constant array (1 .. 8) of access constant String :=
     [new String'("lee_kesler_pressure"),
      new String'("ambrose_walton_pressure"),
      new String'("acentric_factor"),
      new String'("lee_kesler_acentric"),
      new String'("watson_enthalpy"),
      new String'("pitzer_enthalpy"),
      new String'("riedel_enthalpy"),
      new String'("chen_enthalpy")];
   Counts : constant array (1 .. 8) of Natural :=
     [33, 33, 14, 22, 30, 20, 22, 22];

   generic
      type Real is digits <>;
   package Checks is
      procedure Replay (Path : String);
      procedure Properties;
   end Checks;

   package body Checks is
      package Vc is new Ricemath_Chem_Props.Vapor_Cs (Real);
      package Vz is new Ricemath_Chem_Props.Vaporization (Real);
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");

      function Field (Id, Name : String) return Long_Float is
      begin
         for Row of Cases.Rows loop
            if Row (1) = Id and then Row (2) = Name then
               return To_List (Row (3)) (1);
            end if;
         end loop;
         raise Fixture_Error with "case " & Id & " " & Name;
      end Field;

      function V (Id, Name : String) return Real
      is (Real (Field (Id, Name)));

      function Evaluate
        (Index : Positive; Id : String; T : Real; X : Real)
         return Numeric_Result
      is
         function Tc return Real
         is (V (Id, "tc"));
         function Pc return Real
         is (V (Id, "pc"));
         function Om return Real
         is (V (Id, "omega"));
      begin
         return
           (case Index is
              when 1      => Vc.N.Pack (Vc.Lee_Kesler_Pressure (Tc, Pc, Om, T)),
              when 2      =>
                Vc.N.Pack (Vc.Ambrose_Walton_Pressure (Tc, Pc, Om, T)),
              when 3      => Vc.N.Pack (Vc.Acentric_Factor (Pc, X)),
              when 4      => Vc.N.Pack (Vc.Lee_Kesler_Acentric (Tc, Pc, X)),
              when 5      =>
                Vz.N.Pack
                  (Vz.Watson_Enthalpy
                     (Tc, V (Id, "t_ref"), V (Id, "h_ref"), V (Id, "n"), T)),
              when 6      => Vz.N.Pack (Vz.Pitzer_Enthalpy (Tc, Om, T)),
              when 7      => Vz.N.Pack (Vz.Riedel_Enthalpy (Tc, Pc, X)),
              when others => Vz.N.Pack (Vz.Chen_Enthalpy (Tc, Pc, X)));
      end Evaluate;

      --  Given the fixture rows of the eight functions, when they are
      --  replayed, then values are in bound and errors name the input.
      procedure Replay (Path : String) is
         Rows : constant Table := Read (Path);
         Seen : array (Names'Range) of Natural := [others => 0];
      begin
         for Row of Rows.Rows loop
            for I in Names'Range loop
               if Row (1) = Names (I).all then
                  declare
                     T : constant Real :=
                       (if Is_Absent (Row (3))
                        then 1.0
                        else Real (To_Float (Row (3))));
                     X : constant Real :=
                       (if Is_Absent (Row (4))
                        then 1.0
                        else Real (To_Float (Row (4))));
                     R : constant Numeric_Result :=
                       Evaluate (I, Row (2), T, X);
                     E : constant String := Row (6);
                     L : constant String :=
                       Path & " " & Row (1) & " case " & Row (2);
                  begin
                     Seen (I) := Seen (I) + 1;
                     if E = "-" then
                        Assert (R.Ok, L & " unexpected error");
                        Assert
                          (abs (R.Item - To_Float (Row (7)))
                           <= To_Float (Row (9))
                              * Long_Float (Real'Model_Epsilon)
                              * To_Float (Row (8)),
                           L & " tolerance");
                     elsif E = "NoValue" then
                        Assert (not R.Ok and then R.Kind = No_Value, L);
                     else
                        Assert
                          (not R.Ok
                           and then R.Kind = Invalid_Input
                           and then R.Err.Name = E (E'First + 13 .. E'Last),
                           L & " error name");
                     end if;
                  end;
               end if;
            end loop;
         end loop;
         for I in Names'Range loop
            Assert (Seen (I) = Counts (I), Names (I).all & " row count");
         end loop;
      end Replay;

      function Name_Is (R : Numeric_Result; Name : String) return Boolean
      is (not R.Ok and then R.Kind = Invalid_Input and then R.Err.Name = Name);

      --  Given the Rust test inputs, when evaluated, then the properties
      --  and the input check order of the Rust tests hold.
      procedure Properties is
         Tc    : constant Real := 560.0;
         Pc    : constant Real := 4.5e6;
         Nan   : constant Real := Real (To_Float ("nan"));
         Last  : Real;
         Lk    : Real;
         Aw    : Real;
         Eps   : constant Real := Real'Epsilon;
         type Samples is array (Positive range <>) of Real;
         function Lkp (O, T : Real) return Vc.Result
         is (Vc.Lee_Kesler_Pressure (Tc, Pc, O, T));
         function Awp (O, T : Real) return Vc.Result
         is (Vc.Ambrose_Walton_Pressure (Tc, Pc, O, T));
         function Pk (R : Vc.Result) return Numeric_Result
         is (Vc.N.Pack (R));
      begin
         for O of Samples'[-0.2, 0.0, 0.35, 1.5] loop
            Assert (Awp (O, Tc).Item = Pc, "Ambrose-Walton at tc is pc");
         end loop;
         for O of Samples'[-0.2, 0.0, 0.35, 1.0] loop
            Last := 0.0;
            Aw := 0.0;
            for T of Samples'[200.0, 300.0, 400.0, 500.0, 559.0, 560.0] loop
               Lk := Lkp (O, T).Item;
               Assert (Lk > Last and Awp (O, T).Item > Aw, "pressures rise");
               Last := Lk;
               Aw := Awp (O, T).Item;
            end loop;
         end loop;
         for Tb of Samples'[300.0, 370.0, 450.0] loop
            declare
               W : constant Real := Vc.Lee_Kesler_Acentric (Tc, Pc, Tb).Item;
               P : constant Real := Lkp (W, Tb).Item;
            begin
               Assert
                 (abs (P - 101_325.0) <= 1.0e4 * Eps * 101_325.0,
                  "estimate round trip");
            end;
         end loop;
         Assert
           (abs (Vc.Acentric_Factor (Pc, Pc / 10.0).Item) <= 4.0 * Eps,
            "acentric factor zero");
         Assert (Name_Is (Pk (Lkp (0.3, 0.0)), "t"), "t order");
         Assert (Name_Is (Pk (Awp (0.3, 0.0)), "t"), "t order");
         Assert (Name_Is (Pk (Lkp (Nan, 0.0)), "omega"), "omega before t");
         Assert (Name_Is (Pk (Awp (0.3, 560.5)), "t"), "t above tc");
         Assert (Name_Is (Pk (Lkp (0.3, 560.5)), "t"), "t above tc");
         Assert
           (Name_Is (Vc.N.Pack (Vc.Acentric_Factor (0.0, Nan)), "pc"), "pc");
         Assert
           (Name_Is (Vc.N.Pack (Vc.Acentric_Factor (Pc, 0.0)), "psat"),
            "psat");
         Assert
           (Name_Is (Vc.N.Pack (Vc.Lee_Kesler_Acentric (Nan, Nan, Nan)), "tc"),
            "tc");
         Assert
           (Name_Is (Vc.N.Pack (Vc.Lee_Kesler_Acentric (Tc, 0.0, Nan)), "pc"),
            "pc");
         Assert
           (Name_Is (Vc.N.Pack (Vc.Lee_Kesler_Acentric (Tc, Pc, -1.0)), "tb"),
            "tb");
         Assert
           (Name_Is (Vc.N.Pack (Vc.Lee_Kesler_Acentric (Tc, Pc, Tc)), "tb"),
            "tb at tc");
         Assert
           (Vz.Watson_Enthalpy (Tc, 300.0, 3.0e4, 0.38, 300.0).Item = 3.0e4,
            "Watson at t_ref");
         Assert
           (Vz.Watson_Enthalpy (Tc, 300.0, 3.0e4, 0.38, Tc).Item = 0.0,
            "Watson at tc");
         Assert (Vz.Pitzer_Enthalpy (Tc, 0.3, Tc).Item = 0.0, "Pitzer at tc");
         Last := Real'Last;
         for T of Samples'[200.0, 300.0, 400.0, 500.0, 559.0] loop
            Lk := Vz.Pitzer_Enthalpy (Tc, 0.3, T).Item;
            Assert (Lk < Last, "Pitzer falls");
            Last := Lk;
         end loop;
         Lk := Vz.Riedel_Enthalpy (500.0, Pc, 300.0).Item;
         Aw := Vz.Chen_Enthalpy (500.0, Pc, 300.0).Item;
         Assert (abs (Lk - Aw) <= 0.05 * Real'Min (Lk, Aw), "Riedel and Chen");
         Assert
           (Name_Is (Vz.N.Pack (Vz.Watson_Enthalpy (Tc, Tc, 1.0, 1.0, 1.0)),
                     "t_ref"),
            "t_ref must be less than tc");
         Assert
           (Name_Is (Vz.N.Pack (Vz.Chen_Enthalpy (Tc, Pc, Tc)), "tb"),
            "tb must be less than tc");
         Assert
           (Name_Is (Vz.N.Pack (Vz.Pitzer_Enthalpy (Tc, Nan, 0.0)), "omega"),
            "omega");
      end Properties;
   end Checks;

   --  Given f32 and f64 inputs, when evaluated, then the f32 result is the
   --  f64 result rounded to f32.
   procedure Rounded (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package S is new Ricemath_Chem_Props.Vapor_Cs (Float);
      package D is new Ricemath_Chem_Props.Vapor_Cs (Long_Float);
      package Zs is new Ricemath_Chem_Props.Vaporization (Float);
      package Zd is new Ricemath_Chem_Props.Vaporization (Long_Float);
      type Floats is array (Positive range <>) of Float;
      procedure Same (A : Float; B : Long_Float) is
      begin
         Assert (A = Float'Machine (Float (B)), "f32 is the rounded f64");
      end Same;
   begin
      for T of Floats'[250.0, 370.25, 555.5] loop
         Same
           (S.Lee_Kesler_Pressure (560.0, 4.5e6, 0.35, T).Item,
            D.Lee_Kesler_Pressure (560.0, 4.5e6, 0.35, Long_Float (T)).Item);
         Same
           (S.Ambrose_Walton_Pressure (560.0, 4.5e6, 0.35, T).Item,
            D.Ambrose_Walton_Pressure
              (560.0, 4.5e6, 0.35, Long_Float (T)).Item);
         Same
           (S.Lee_Kesler_Acentric (560.0, 4.5e6, T).Item,
            D.Lee_Kesler_Acentric (560.0, 4.5e6, Long_Float (T)).Item);
         Same
           (S.Acentric_Factor (4.5e6, T).Item,
            D.Acentric_Factor (4.5e6, Long_Float (T)).Item);
      end loop;
      Same
        (Zs.Pitzer_Enthalpy (560.0, 0.3, 300.0).Item,
         Zd.Pitzer_Enthalpy (560.0, 0.3, 300.0).Item);
      Same
        (Zs.Watson_Enthalpy (560.0, 300.0, 3.0e4, 0.38, 400.0).Item,
         Zd.Watson_Enthalpy (560.0, 300.0, 3.0e4, 0.38, 400.0).Item);
   end Rounded;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Checks (Float);
      package Double is new Checks (Long_Float);
   begin
      Single.Replay ("tests/fixtures/values_f32.tsv");
      Double.Replay ("tests/fixtures/values.tsv");
   end Test_Replay;

   procedure Test_Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Single is new Checks (Float);
      package Double is new Checks (Long_Float);
   begin
      Single.Properties;
      Double.Properties;
   end Test_Properties;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay'Access, "Vapor_Cs and Vaporization fixture replay");
      Register_Routine
        (T, Test_Properties'Access, "Vapor_Cs and Vaporization properties");
      Register_Routine (T, Rounded'Access, "f32 equals rounded f64");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Vapor_Cs and Vaporization");
   end Name;
end Vapor_Cs_Suite;
