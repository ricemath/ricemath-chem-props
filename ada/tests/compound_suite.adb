with AUnit.Assertions;
with Interfaces;
with Ricemath_Chem_Props.Compound;

package body Compound_Suite is

   use AUnit.Assertions;
   package C renames Ricemath_Chem_Props.Compound;
   use type Interfaces.Unsigned_64;
   use type C.Optional_Cid;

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
   function Failed (R : C.Result) return String is
     (if C.Is_Ok (R) then "ok" else C.Error_Of (R).Name);

   --  The Rust test checks_in_order.
   procedure Test_Checks_In_Order
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      One : constant C.Optional_Cid := (True, 1);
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
      Assert
        (Failed (C.New_Compound ("x", "", False, Zero)) = "cid", "cid");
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
        (Failed (C.New_Compound (" ", "", False, C.No_Cid)) = "name",
         "blank");
   end Test_Accessors;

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
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Chem_Props.Compound");
   end Name;

end Compound_Suite;
