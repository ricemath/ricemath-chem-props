with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Chem_Props.Vapor_Cs;
with Ricemath_Chem_Props.Vaporization;

package body Vapor_Cs_Suite is
   use AUnit.Assertions;
   use Ricemath_Chem_Props;
   use Fixture_Reader;

   type Name_Access is access constant String;
   Names  : constant array (1 .. 8) of Name_Access :=
     [new String'("lee_kesler_pressure"), new String'("ambrose_walton_pressure"),
      new String'("acentric_factor"), new String'("lee_kesler_acentric"),
      new String'("watson_enthalpy"), new String'("pitzer_enthalpy"),
      new String'("riedel_enthalpy"), new String'("chen_enthalpy")];
   Counts : constant array (1 .. 8) of Natural :=
     [33, 33, 14, 22, 30, 20, 22, 22];

   generic
      type Real is digits <>;
   procedure Replay (Path : String);

   procedure Replay (Path : String) is
      package Vc is new Ricemath_Chem_Props.Vapor_Cs (Real);
      package Vz is new Ricemath_Chem_Props.Vaporization (Real);
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");
      Rows  : constant Table := Read (Path);
      Seen  : array (Names'Range) of Natural := [others => 0];

      function V (Id, Name : String) return Real is
      begin
         for Row of Cases.Rows loop
            if Row (1) = Id and then Row (2) = Name then
               return Real (To_List (Row (3)) (1));
            end if;
         end loop;
         raise Fixture_Error with "case " & Id & " " & Name;
      end V;

      function Evaluate
        (Index : Positive; Id : String; T, X : Real) return Numeric_Result
      is
         Tc : constant Real := V (Id, "tc");
         Pc : constant Real := V (Id, "pc");
         Om : constant Real := V (Id, "omega");
      begin
         return
           (case Index is
              when 1 => Vc.N.Pack (Vc.Lee_Kesler_Pressure (Tc, Pc, Om, T)),
              when 2 => Vc.N.Pack (Vc.Ambrose_Walton_Pressure (Tc, Pc, Om, T)),
              when 3 => Vc.N.Pack (Vc.Acentric_Factor (Pc, X)),
              when 4 => Vc.N.Pack (Vc.Lee_Kesler_Acentric (Tc, Pc, X)),
              when 5 =>
                Vz.N.Pack
                  (Vz.Watson_Enthalpy
                     (Tc, V (Id, "t_ref"), V (Id, "h_ref"), V (Id, "n"), T)),
              when 6 => Vz.N.Pack (Vz.Pitzer_Enthalpy (Tc, Om, T)),
              when 7 => Vz.N.Pack (Vz.Riedel_Enthalpy (Tc, Pc, X)),
              when others => Vz.N.Pack (Vz.Chen_Enthalpy (Tc, Pc, X)));
      end Evaluate;

      function Arg (Cell : String) return Real
      is (if Is_Absent (Cell) then 1.0 else Real (To_Float (Cell)));
   begin
      for Row of Rows.Rows loop
         for I in Names'Range when Row (1) = Names (I).all loop
            declare
               R : constant Numeric_Result :=
                 Evaluate (I, Row (2), Arg (Row (3)), Arg (Row (4)));
               E : constant String := Row (6);
               L : constant String := Path & " " & Row (1) & " " & Row (2);
            begin
               Seen (I) := Seen (I) + 1;
               if E = "-" then
                  Assert (R.Ok, L & " unexpected error");
                  Assert
                    (abs (R.Item - To_Float (Row (7)))
                     <= To_Float (Row (9)) * Long_Float (Real'Model_Epsilon)
                        * To_Float (Row (8)),
                     L & " tolerance");
               elsif E = "NoValue" then
                  Assert (not R.Ok and then R.Kind = No_Value, L);
               else
                  Assert
                    (not R.Ok and then R.Kind = Invalid_Input
                     and then R.Err.Name = E (E'First + 13 .. E'Last),
                     L & " error name");
               end if;
            end;
         end loop;
      end loop;
      for I in Names'Range loop
         Assert (Seen (I) = Counts (I), Names (I).all & " row count");
      end loop;
   end Replay;

   procedure Replay_Single is new Replay (Float);
   procedure Replay_Double is new Replay (Long_Float);

   --  Given the fixture rows of the eight functions, when they are replayed
   --  in f32 and f64, then values are in bound and errors name the input.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Single ("tests/fixtures/values_f32.tsv");
      Replay_Double ("tests/fixtures/values.tsv");
   end Test_Replay;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Replay'Access, "Vapor_Cs and Vaporization fixture replay");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Vapor_Cs and Vaporization");
   end Name;
end Vapor_Cs_Suite;
