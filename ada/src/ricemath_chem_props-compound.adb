package body Ricemath_Chem_Props.Compound
  with SPARK_Mode => On
is

   use type Interfaces.Unsigned_64;

   function Is_Inchikey (Key : String) return Boolean is
   begin
      if Key'Length /= Inchikey_Len then
         return False;
      end if;
      for I in 0 .. Inchikey_Len - 1 loop
         declare
            C : constant Character := Key (Key'First + I);
         begin
            if I = 14 or else I = 25 then
               if C /= '-' then
                  return False;
               end if;
            elsif C not in 'A' .. 'Z' then
               return False;
            end if;
         end;
      end loop;
      return True;
   end Is_Inchikey;

   --  The white space of ASCII, as the Rust trim sees it.
   function Is_Blank (Text : String) return Boolean is
   begin
      for C of Text loop
         if C not in ' ' | ASCII.HT | ASCII.LF | ASCII.VT | ASCII.FF | ASCII.CR
         then
            return False;
         end if;
      end loop;
      return True;
   end Is_Blank;

   function Fail (Name, Reason : String) return Result
   with Pre => Name'First = 1 and then Reason'First = 1
   is
      E : constant Error := Invalid (Name, Reason);
   begin
      return
        (Ok                => False,
         Name_Length       => 0,
         Err_Name_Length   => Name'Length,
         Err_Reason_Length => Reason'Length,
         Err               => E);
   end Fail;

   function New_Compound
     (Name         : String;
      Inchikey     : String;
      Has_Inchikey : Boolean;
      Cid          : Optional_Cid) return Result is
   begin
      if Is_Blank (Name) then
         return Fail ("name", "must not be empty");
      end if;
      if Has_Inchikey and then not Is_Inchikey (Inchikey) then
         return Fail ("inchikey", "is not of the form of a standard InChIKey");
      end if;
      if Cid.Present and then Cid.Value = 0 then
         return Fail ("cid", "must be greater than 0");
      end if;
      return
        (Ok                => True,
         Name_Length       => Name'Length,
         Err_Name_Length   => 0,
         Err_Reason_Length => 0,
         Item              =>
           (Name_Length  => Name'Length,
            Name_Text    => Name,
            Has_Inchikey => Has_Inchikey,
            Key          =>
              (if Has_Inchikey then Inchikey else [1 .. Inchikey_Len => ' ']),
            Cid_Value    => Cid));
   end New_Compound;

   function Is_Ok (R : Result) return Boolean
   is (R.Ok);

   function Value (R : Result) return Compound
   is (R.Item);

   function Error_Of (R : Result) return Error
   is (R.Err);

   function Name (C : Compound) return String
   is (C.Name_Text);

   function Has_Key (C : Compound) return Boolean
   is (C.Has_Inchikey);

   function Inchikey (C : Compound) return String
   is (if C.Has_Inchikey then C.Key else "");

   function Cid (C : Compound) return Optional_Cid
   is (C.Cid_Value);

end Ricemath_Chem_Props.Compound;
