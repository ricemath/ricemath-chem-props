with Ada.Environment_Variables;
with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture;
with Interfaces;
with Ricemath_Chem_Props.Floats;
with Ricemath_Chem_Props.Libm;
with Ricemath_Chem_Props;

package body Chem_Props_Suite is

   use AUnit.Assertions;
   use type Interfaces.Unsigned_64;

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

   procedure Count
     (File : String; Expected : Natural; Columns : Natural)
   is
      Table : constant Fixture.Table := Fixture.Read (File);
   begin
      Assert
        (Natural (Table.Rows.Length) = Expected,
         File & ": rows" & Table.Rows.Length'Image);
      Assert
        (Natural (Table.Columns.Length) = Columns,
         File & ": columns" & Table.Columns.Length'Image);
   end Count;

   --  The row counts of the Go reader: the lines that do not start with "#", less the header.
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Count ("tests/fixtures/cases.tsv", 1324, 3);
      Count ("tests/fixtures/records.tsv", 28, 2);
      Count ("tests/fixtures/values.tsv", 1114, 9);
      Count ("tests/fixtures/values_f32.tsv", 1114, 9);
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "ada/tests/data/bad_row.tsv";
   begin
      declare
         Table : constant Fixture.Table := Fixture.Read (Path);
      begin
         Assert (False, "no error for a bad row" & Table.Rows.Length'Image);
      end;
   exception
      when E : Fixture.Fixture_Error =>
         Assert
           (Ada.Exceptions.Exception_Message (E)
            = Path & ":4: got 2 fields, want 3",
            Ada.Exceptions.Exception_Message (E));
   end Test_Bad_Row;

   procedure Test_Parse_And_Replay_Rules
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      V  : Long_Float;
      Ok : Boolean;
   begin
      Fixture.Parse_Float ("1.5e-3", V, Ok);
      Assert (Ok and then Fixture.Same_Bits (V, 1.5e-3), "finite");
      Fixture.Parse_Float ("-inf", V, Ok);
      Assert (Ok and then V < -Long_Float'Last, "-inf");
      Fixture.Parse_Float ("nan", V, Ok);
      Assert (Ok and then V /= V, "nan");
      Fixture.Parse_Float ("-", V, Ok);
      Assert (not Ok, "absent");
      Fixture.Parse_Float ("", V, Ok);
      Assert (not Ok, "empty");
      Assert (Fixture.Within (1.0, 1.0, 0.0, 1.0, 0.0), "exact");
      Assert (not Fixture.Within (1.0, 1.1, 1.0, 1.0e-3, 1.0), "outside");
      Assert (not Fixture.Within (V, 1.0, 1.0, 1.0, 1.0), "NaN is false");
      Assert (not Fixture.Same_Bits (0.0, -0.0), "signed zero");
      Assert (Fixture.Error_Matches ("InvalidInput:t", True, "t"), "name");
      Assert (not Fixture.Error_Matches ("InvalidInput:t", True, "p"), "other");
      Assert (Fixture.Error_Matches ("NoValue", False, ""), "no value");
   end Test_Parse_And_Replay_Rules;

   function Hex (S : String) return Interfaces.Unsigned_64
   is (Interfaces.Unsigned_64'Value ("16#" & S & "#"));

   --  Each line of the table is the bits that the Rust libm crate gave.
   procedure Test_Libm_Bits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Table : constant Fixture.Table :=
        Fixture.Read ("ada/tests/data/libm_bits.tsv");
      Seen  : Natural := 0;
   begin
      for Row of Table.Rows loop
         declare
            X : constant Long_Float :=
              Ricemath_Chem_Props.Libm.From_Bits (Hex (Row (2)));
            N : constant Integer := Integer'Value (Row (3));
            Want : constant Interfaces.Unsigned_64 := Hex (Row (4));
            Got  : constant Long_Float :=
              (if Row (1) = "exp"
               then Ricemath_Chem_Props.Libm.Exp (X)
               else Ricemath_Chem_Props.Libm.Scalbn (X, N));
         begin
            Seen := Seen + 1;
            Assert
              (Ricemath_Chem_Props.Libm.To_Bits (Got) = Want,
               Row (1) & " " & Row (2) & " " & Row (3) & " line"
               & Seen'Image);
         end;
      end loop;
      Assert (Seen > 500, "rows" & Seen'Image);
   end Test_Libm_Bits;

   procedure Test_Float_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package F32 is new Ricemath_Chem_Props.Floats (Float);
      package F64 is new Ricemath_Chem_Props.Floats (Long_Float);
      Digits_32 : constant String := F32.Mantissa_Digits'Image;
      Digits_64 : constant String := F64.Mantissa_Digits'Image;
      Half      : constant Long_Float := F32.To_F64 (F32.From_F64 (0.5));
   begin
      Assert (Digits_32 = " 24" and then Digits_64 = " 53", "digits");
      Assert (Fixture.Same_Bits (Half, 0.5), "0.5");
      Assert
        (Fixture.Same_Bits (F64.To_F64 (F64.Epsilon), 2.0**(-52))
         and then Fixture.Same_Bits (F32.To_F64 (F32.Epsilon), 2.0**(-23)),
         "epsilon");
   end Test_Float_Helpers;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "Fixture row counts equal Go");
      Register_Routine (T, Test_Bad_Row'Access, "A bad row names the line");
      Register_Routine
        (T, Test_Parse_And_Replay_Rules'Access, "Parse and replay rules");
      Register_Routine (T, Test_Libm_Bits'Access, "libm ports give Rust bits");
      Register_Routine (T, Test_Float_Helpers'Access, "Float helpers");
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
