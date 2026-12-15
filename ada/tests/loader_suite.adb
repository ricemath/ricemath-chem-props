with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Chem_Props.Loader;

package body Loader_Suite is

   use AUnit.Assertions;
   use Ricemath_Chem_Props;
   use Fixture_Reader;

   Records : constant Table := Read ("tests/fixtures/records.tsv");

   function Line_Of (Id : String) return String is
   begin
      for Row of Records.Rows loop
         if Row (1) = Id then
            return Row (2);
         end if;
      end loop;
      raise Fixture_Error with "record " & Id;
   end Line_Of;

   --  The fixture id of the record that a case names.
   function Record_Id (Cases : Table; Id : String) return String is
   begin
      for Row of Cases.Rows loop
         if Row (1) = Id and then Row (2) = "record" then
            return Row (3);
         end if;
      end loop;
      raise Fixture_Error with "case " & Id;
   end Record_Id;

   generic
      type Real is digits <>;
   package Checks is
      procedure Replay (Path : String);
      procedure Properties;
   end Checks;

   package body Checks is
      package L is new Ricemath_Chem_Props.Loader (Real);
      package Wide is new Ricemath_Chem_Props.Loader (Long_Float);
      use type L.Parse_Status;
      Cases : constant Table := Read ("tests/fixtures/cases.tsv");

      function Within (Y, O, K, Scale : Long_Float) return Boolean
      is (abs (Y - O) <= K * Long_Float (Real'Model_Epsilon) * Scale);

      function Output (P : L.Line_Record; I : Natural) return Long_Float
      is (case I is
            when 0      => P.Tmin,
            when 1      => P.Tmax,
            when others => P.Coefficient (I - 1));

      --  Given the fixture rows of parse_record and record_eval, when they
      --  are replayed, then values are in bound and errors name the input.
      procedure Replay (Path : String) is
         Rows   : constant Table := Read (Path);
         Values : array (1 .. 2) of Natural := [0, 0];
         Errors : array (1 .. 2) of Natural := [0, 0];
      begin
         for Row of Rows.Rows loop
            if Row (1) in "parse_record" | "record_eval" then
               declare
                  Slot  : constant Positive :=
                    (if Row (1) = "parse_record" then 1 else 2);
                  Parse : constant L.Parse_Result :=
                    L.Parse_Record (Line_Of (Record_Id (Cases, Row (2))));
                  E     : constant String := Row (6);
                  Label : constant String :=
                    Path & " " & Row (1) & " " & Row (2);
                  Y     : Long_Float := 0.0;
                  Fail  : Boolean := False;
                  Name  : String (1 .. 12) := [others => ' '];
                  Last  : Natural := 0;
               begin
                  if Slot = 2 and then Parse.Status = L.Parsed then
                     declare
                        R : constant L.Result :=
                          L.Record_Eval
                            (Parse.Line, Real (To_Float (Row (3))));
                     begin
                        Fail := not R.Ok;
                        if R.Ok then
                           Y := Long_Float (R.Item);
                        elsif R.Err.Kind = Invalid_Input then
                           Last := Natural'Min (R.Err.Name'Length, 12);
                           Name (1 .. Last) := R.Err.Name (1 .. Last);
                        else
                           Name (1 .. 7) := "NoValue";
                           Last := 7;
                        end if;
                     end;
                  elsif Slot = 1 and then Parse.Status = L.Parsed then
                     Y := Output (Parse.Line, Natural'Value (Row (5)));
                  else
                     Fail := True;
                     if Parse.Status = L.Failed then
                        Last := Natural'Min (Parse.Err.Name'Length, 12);
                        Name (1 .. Last) := Parse.Err.Name (1 .. Last);
                     end if;
                  end if;
                  if E = "-" then
                     Values (Slot) := Values (Slot) + 1;
                     Assert (not Fail, Label & " unexpected error");
                     Assert
                       (Within
                          (Y,
                           To_Float (Row (7)),
                           To_Float (Row (9)),
                           To_Float (Row (8))),
                        Label & " tolerance");
                  else
                     Errors (Slot) := Errors (Slot) + 1;
                     Assert (Fail, Label & " expected " & E);
                     Assert
                       (E = "NoValue"
                        or else E (E'First + 13 .. E'Last) = Name (1 .. Last),
                        Label & " error name " & Name (1 .. Last));
                  end if;
               end;
            end if;
         end loop;
         Assert
           (Values = [104, 60] and Errors = [16, 24], Path & " row counts");
      end Replay;

      function Name_Of (S : String) return String is
         P : constant L.Parse_Result := L.Parse_Record (S);
      begin
         return (if P.Status = L.Failed then P.Err.Name else "ok");
      end Name_Of;

      --  The Rust tests: blank lines, padding, error order, t bounds, and
      --  one rounding of the f64 result to the type.
      procedure Properties is
         type Samples is array (Positive range <>) of Real;
         R   : constant L.Parse_Result :=
           L.Parse_Record ("invented;;;p;antoine;1;2;1 2 3");
         Pad : constant String :=
           " " & ASCII.HT & "invented " & ASCII.HT & ";;; p ;antoine; 1 ;2 ;";
      begin
         for I in 1 .. 4 loop
            Assert
              (L.Parse_Record
                 (case I is
                    when 1      => "",
                    when 2      => "   " & ASCII.HT & " ",
                    when 3      => "# comment",
                    when others => " " & ASCII.HT & " # comment")
                 .Status
               = L.Blank,
               "blank line");
         end loop;
         Assert (Name_Of (";bad;bad;p;bad;bad;bad;bad") = "name", "name");
         Assert (Name_Of ("x;bad;bad;p;bad;bad;bad;bad") = "inchikey", "key");
         Assert
           (Name_Of ("x;;18446744073709551616;p;bad;bad;bad;bad") = "cid",
            "cid");
         Assert (Name_Of ("x;;;p;bad;bad;bad;bad") = "form", "form");
         Assert (Name_Of ("x;;;p;antoine;NaN;bad;bad") = "tmin", "tmin");
         Assert (Name_Of ("x;;;p;antoine;1;0;bad") = "tmax", "tmax");
         Assert
           (Name_Of ("x;;;p;antoine;1;2;1 2 inf") = "coefficients", "coef");
         Assert (Name_Of ("x;;;p;antoine;1;2;1 2") = "coefficients", "few");
         Assert
           (Name_Of ("x;;;p;antoine;1;2;1 2 3 4") = "coefficients", "many");
         Assert (Name_Of ("a;b") = "fields", "fields");
         Assert (R.Status = L.Parsed, "parsed");
         for T of
           Samples'
             [Real (To_Float ("nan")),
              Real (To_Float ("inf")),
              0.0,
              -1.0,
              0.5,
              2.5]
         loop
            declare
               E : constant L.Result := L.Record_Eval (R.Line, T);
            begin
               Assert (not E.Ok and then E.Err.Name = "t", "t is checked");
            end;
         end loop;
         declare
            Padded : constant L.Parse_Result := L.Parse_Record (Pad & "1 2 3");
            Direct : constant Wide.Parse_Result :=
              Wide.Parse_Record (Pad & "1 2 3");
         begin
            Assert
              (Padded.Status = L.Parsed
               and then Padded.Line.Tmax = 2.0
               and then Padded.Line.Count = 3
               and then (for all I in 4 .. 8 =>
                           Padded.Line.Coefficient (I) = 0.0),
               "field white space");
            Assert
              (L.Record_Eval (Padded.Line, 1.5).Item
               = Real (Wide.Record_Eval (Direct.Line, 1.5).Item),
               "one rounding of the f64 result");
         end;
      end Properties;
   end Checks;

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
        (T, Test_Replay'Access, "Loader fixture replay, both precisions");
      Register_Routine
        (T, Test_Properties'Access, "Loader Rust tests: blanks, order, t");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Loader");
   end Name;
end Loader_Suite;
