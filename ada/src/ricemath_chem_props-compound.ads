--  The key of a compound: a name, an optional InChIKey and an optional
--  PubChem CID. A port of src/compound.rs. The unit has no float.

with Interfaces;

package Ricemath_Chem_Props.Compound
  with SPARK_Mode => On
is

   --  A checked compound key. The fields are copied.
   type Compound (Name_Length : Natural) is private;

   --  A CID that may be absent. A CID of 0 is not the same as absent.
   type Optional_Cid is record
      Present : Boolean := False;
      Value   : Interfaces.Unsigned_64 := 0;
   end record;

   No_Cid : constant Optional_Cid := (Present => False, Value => 0);

   --  Ok is True when the key is valid. Else Err holds the error.
   type Result
     (Ok                : Boolean;
      Name_Length       : Natural;
      Err_Name_Length   : Natural;
      Err_Reason_Length : Natural)
   is
     private;

   --  Formula: none. Units: none (identifiers).
   --  True when Key has 14 upper-case letters, '-', 10 upper-case
   --  letters, '-', 1 upper-case letter. The check digit is not verified.
   --  Errors: none. Any string is accepted.
   function Is_Inchikey (Key : String) return Boolean
   with Post => (if Is_Inchikey'Result then Key'Length = Inchikey_Len);

   --  Formula: none. Units: none (identifiers).
   --  Makes a checked key. Has_Inchikey False means no key; then
   --  Inchikey is ignored. The name is kept as given.
   --  Errors (Invalid_Input), in this order: name (empty or only white
   --  space), inchikey (not of the form of Is_Inchikey), cid (0).
   function New_Compound
     (Name         : String;
      Inchikey     : String;
      Has_Inchikey : Boolean;
      Cid          : Optional_Cid) return Result;

   --  Formula: none. Units: none. Errors: none. True for a valid key.
   function Is_Ok (R : Result) return Boolean;

   --  Formula: none. Units: none. Requires an Ok result; no errors.
   --  Returns the checked key.
   function Value (R : Result) return Compound
   with Pre => Is_Ok (R);

   --  Formula: none. Units: none. Requires a failed result; no errors.
   --  Returns the validation error.
   function Error_Of (R : Result) return Error
   with Pre => not Is_Ok (R);

   --  The name, as the caller gave it. Formula: none. Units: none.
   --  Errors: none.
   function Name (C : Compound) return String;

   --  True for a supplied InChIKey. Formula: none. Units: none.
   --  Errors: none.
   function Has_Key (C : Compound) return Boolean;

   --  The key text. Empty when Has_Key is False. Formula: none.
   --  Units: none. Errors: none.
   function Inchikey (C : Compound) return String;

   --  The PubChem CID, if given. Formula: none. Units: none. Errors: none.
   function Cid (C : Compound) return Optional_Cid;

private

   type Compound (Name_Length : Natural) is record
      Name_Text    : String (1 .. Name_Length);
      Has_Inchikey : Boolean;
      Key          : String (1 .. Inchikey_Len);
      Cid_Value    : Optional_Cid;
   end record;

   type Result
     (Ok                : Boolean;
      Name_Length       : Natural;
      Err_Name_Length   : Natural;
      Err_Reason_Length : Natural)
   is record
      case Ok is
         when True =>
            Item : Compound (Name_Length);

         when False =>
            Err : Error (Invalid_Input, Err_Name_Length, Err_Reason_Length);
      end case;
   end record;

end Ricemath_Chem_Props.Compound;
