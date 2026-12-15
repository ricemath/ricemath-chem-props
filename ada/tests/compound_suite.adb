with Ada.Strings.UTF_Encoding.Wide_Wide_Strings;
with AUnit.Assertions;
with Interfaces;
with Ricemath_Chem_Props.Compound;

package body Compound_Suite is

   use AUnit.Assertions;
   package C renames Ricemath_Chem_Props.Compound;
   use type Interfaces.Unsigned_64;
   use type C.Optional_Cid;
   use type Ricemath_Chem_Props.Error_Kind;

   Key : constant String := "AAAAAAAAAAAAAA-BBBBBBBBBB-N";

   --  The Rust test inchikey_form.
   procedure Test_Inchikey_Form (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Assert (C.Is_Inchikey (Key), "valid key");
      Assert (not C.Is_Inchikey ("AAAAAAAAAAAAAA-BBBBBBBBBB"), "short");
      Assert (not C.Is_Inchikey ("aAAAAAAAAAAAAA-BBBBBBBBBB-N"), "lower");
      Assert (not C.Is_Inchikey ("AAAAAAAAAAAAAAABBBBBBBBBB-N"), "no dash");
      Assert (not C.Is_Inchikey ("AAAAAAAAAAAAAA-BBBBBBBBBB-NN"), "long");
      Assert (not C.Is_Inchikey ("invalid key"), "doc example");
      Assert (not C.Is_Inchikey (""), "empty");
   end Test_Inchikey_Form;

   --  The name of the failing input, or "ok".
   function Failed (R : C.Result) return String
   is (if C.Is_Ok (R) then "ok" else C.Error_Of (R).Name);

   --  The Rust test checks_in_order.
   procedure Test_Checks_In_Order (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      One  : constant C.Optional_Cid := (True, 1);
      Zero : constant C.Optional_Cid := (True, 0);
   begin
      Assert (Failed (C.New_Compound ("x", "", False, One)) = "ok", "ok");
      Assert
        (Failed (C.New_Compound ("", "bad", True, Zero)) = "name", "name");
      Assert
        (Failed (C.New_Compound (" ", "bad", True, Zero)) = "name",
         "blank name");
      Assert
        (Failed (C.New_Compound ("x", "bad", True, Zero)) = "inchikey",
         "inchikey");
      Assert (Failed (C.New_Compound ("x", "", False, Zero)) = "cid", "cid");
      declare
         R : constant C.Result := C.New_Compound ("x", Key, True, C.No_Cid);
      begin
         Assert (C.Is_Ok (R), "key ok");
         Assert (C.Name (C.Value (R)) = "x", "name");
         Assert (C.Has_Key (C.Value (R)), "has key");
         Assert (C.Inchikey (C.Value (R)) = Key, "key");
         Assert (not C.Cid (C.Value (R)).Present, "no cid");
      end;
   end Test_Checks_In_Order;

   --  The error texts equal the Rust texts.
   procedure Test_Error_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Chem_Props;
   begin
      Assert
        (Message (C.Error_Of (C.New_Compound ("", "", False, C.No_Cid)))
         = "invalid input name: must not be empty",
         "name text");
      Assert
        (Message (C.Error_Of (C.New_Compound ("x", "bad", True, C.No_Cid)))
         = "invalid input inchikey: is not of the form of a standard "
           & "InChIKey",
         "key text");
      Assert
        (Message (C.Error_Of (C.New_Compound ("x", "", False, (True, 0))))
         = "invalid input cid: must be greater than 0",
         "cid text");
   end Test_Error_Text;

   --  The doc examples: the name keeps its white space, the CID is kept.
   procedure Test_Accessors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant C.Result :=
        C.New_Compound (" test liquid ", Key, True, (True, 1234));
   begin
      Assert (C.Is_Ok (R), "ok");
      Assert (C.Name (C.Value (R)) = " test liquid ", "name kept");
      Assert (C.Cid (C.Value (R)) = (True, 1234), "cid");
      Assert (C.Inchikey (C.Value (R)) = Key, "key");
      Assert
        (Failed (C.New_Compound (" ", "", False, C.No_Cid)) = "name", "blank");
   end Test_Accessors;

   --  Given Rust whitespace, when used alone, then name fails first.
   procedure Test_Unicode_Blanks (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use Ada.Strings.UTF_Encoding.Wide_Wide_Strings;
      type Code_Points is array (Positive range <>) of Natural;
      Points : constant Code_Points :=
        [9,
         10,
         11,
         12,
         13,
         32,
         16#85#,
         16#A0#,
         16#1680#,
         16#2000#,
         16#2001#,
         16#2002#,
         16#2003#,
         16#2004#,
         16#2005#,
         16#2006#,
         16#2007#,
         16#2008#,
         16#2009#,
         16#200A#,
         16#2028#,
         16#2029#,
         16#202F#,
         16#205F#,
         16#3000#];
   begin
      for Point of Points loop
         declare
            Blank : constant String :=
              Encode ([1 => Wide_Wide_Character'Val (Point)]);
            R     : constant C.Result :=
              C.New_Compound (" " & Blank & ASCII.HT, "bad", True, (True, 0));
         begin
            Assert (not C.Is_Ok (R), "Unicode blank accepted" & Point'Image);
            Assert
              (C.Error_Of (R).Kind = Ricemath_Chem_Props.Invalid_Input
               and then C.Error_Of (R).Name = "name"
               and then C.Error_Of (R).Reason = "must not be empty",
               "Unicode name error" & Point'Image);
            declare
               Named : constant C.Result :=
                 C.New_Compound (Blank & "x" & Blank, "", False, C.No_Cid);
            begin
               Assert (C.Is_Ok (Named), "nonblank Unicode name");
               Assert
                 (C.Name (C.Value (Named)) = Blank & "x" & Blank,
                  "Unicode name preserved");
            end;
         end;
      end loop;
   end Test_Unicode_Blanks;

   --  Given nearby non-whitespace scalars, then the name stays valid.
   procedure Test_Unicode_Nonblanks
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use Ada.Strings.UTF_Encoding.Wide_Wide_Strings;
      type Code_Points is array (Positive range <>) of Natural;
      Points : constant Code_Points :=
        [0,
         28,
         31,
         16#84#,
         16#86#,
         16#9F#,
         16#A1#,
         16#167F#,
         16#1681#,
         16#180E#,
         16#1FFF#,
         16#200B#,
         16#2027#,
         16#202A#,
         16#202E#,
         16#2030#,
         16#205E#,
         16#2060#,
         16#2FFF#,
         16#3001#,
         16#FEFF#,
         16#10FFFF#];
   begin
      for Point of Points loop
         declare
            Text : constant String :=
              Encode ([1 => Wide_Wide_Character'Val (Point)]);
            R    : constant C.Result :=
              C.New_Compound (Text, "", False, C.No_Cid);
         begin
            Assert (C.Is_Ok (R), "nonblank scalar rejected" & Point'Image);
            Assert (C.Name (C.Value (R)) = Text, "scalar preserved");
         end;
      end loop;
   end Test_Unicode_Nonblanks;

   --  Given any byte at each position, only ASCII letters and dashes pass.
   procedure Test_Key_Bytes (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Candidate : String := Key;
   begin
      for Position in Candidate'Range loop
         for Byte in Character loop
            Candidate := Key;
            Candidate (Position) := Byte;
            Assert
              (C.Is_Inchikey (Candidate)
               = (if Position in 15 | 26
                  then Byte = '-'
                  else Byte in 'A' .. 'Z'),
               "key byte" & Position'Image & Character'Pos (Byte)'Image);
         end loop;
      end loop;
   end Test_Key_Bytes;

   --  Given nonblank text and absent fields, then values retain their meaning.
   procedure Test_Bounds_And_Options
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Text        : constant String (5 .. 7) := " x ";
      Shifted_Key : constant String (10 .. 36) := Key;
      Empty       : constant String (4 .. 3) := "";
      R           : constant C.Result :=
        C.New_Compound
          (Text, Shifted_Key, True, (True, Interfaces.Unsigned_64'Last));
      Missing     : constant C.Result :=
        C.New_Compound ("x", "ignored", False, C.No_Cid);
   begin
      Assert (C.Is_Inchikey (Shifted_Key), "shifted key bounds");
      Assert (C.Is_Ok (R), "shifted constructor bounds");
      Assert (C.Name (C.Value (R)) = Text, "shifted name preserved");
      Assert (C.Inchikey (C.Value (R)) = Key, "shifted key preserved");
      Assert
        (C.Cid (C.Value (R)) = (True, Interfaces.Unsigned_64'Last),
         "full u64 CID range");
      Assert (C.Is_Ok (Missing), "absent identifiers");
      Assert (not C.Has_Key (C.Value (Missing)), "absent key flag");
      Assert (C.Inchikey (C.Value (Missing)) = "", "absent key text");
      Assert (C.Cid (C.Value (Missing)) = C.No_Cid, "absent CID");
      Assert
        (Failed (C.New_Compound (Empty, Empty, False, C.No_Cid)) = "name",
         "empty shifted name");
   end Test_Bounds_And_Options;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Inchikey_Form'Access, "Is_Inchikey form");
      Register_Routine
        (T, Test_Checks_In_Order'Access, "New_Compound checks in order");
      Register_Routine
        (T, Test_Error_Text'Access, "New_Compound error text equals Rust");
      Register_Routine (T, Test_Accessors'Access, "Compound accessors");
      Register_Routine
        (T, Test_Unicode_Blanks'Access, "Rust Unicode blank names");
      Register_Routine
        (T, Test_Key_Bytes'Access, "All key bytes and positions");
      Register_Routine
        (T, Test_Unicode_Nonblanks'Access, "Unicode whitespace boundaries");
      Register_Routine
        (T,
         Test_Bounds_And_Options'Access,
         "String bounds and optional fields");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Chem_Props.Compound");
   end Name;

end Compound_Suite;
