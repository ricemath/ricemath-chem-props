with Ada.Containers;
with Ada.Strings.Fixed;
with Interfaces;
with Ada.Text_IO;
with Interfaces.C;
with Interfaces.C.Strings;
with System;
with Ricemath_Chem_Props.Libm;

package body Fixture is

   use type Ada.Containers.Count_Type;
   use type Interfaces.C.size_t;
   use type Interfaces.Unsigned_64;

   function C_Strtod
     (S : Interfaces.C.Strings.chars_ptr; Last : System.Address)
      return Interfaces.C.double
   with Import, Convention => C, External_Name => "strtod";

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Left));

   procedure Split (Line : String; Fields : in out String_Vectors.Vector) is
      Start : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Fields.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Fields.Append (Line (Start .. Line'Last));
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with "read fixture: " & Path;
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : String_Vectors.Vector;
         begin
            Number := Number + 1;
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Split (Line, Fields);
               if Result.Columns.Is_Empty then
                  Result.Columns := Fields;
               elsif Fields.Length /= Result.Columns.Length then
                  Ada.Text_IO.Close (File);
                  raise Fixture_Error
                    with
                      Path & ":" & Image (Number) & ": got "
                      & Image (Natural (Fields.Length)) & " fields, want "
                      & Image (Natural (Result.Columns.Length));
               else
                  Result.Rows.Append (Fields);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Path & ": fixture header missing";
      end if;
      return Result;
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   procedure Parse_Float
     (Field : String; Value : out Long_Float; Present : out Boolean)
   is
      Text  : Interfaces.C.Strings.chars_ptr;
      Last  : aliased Interfaces.C.Strings.chars_ptr;
      Used  : Interfaces.C.size_t;
   begin
      Value := 0.0;
      Present := False;
      if Field = "-" or else Field = "" then
         return;
      end if;
      Text := Interfaces.C.Strings.New_String (Field);
      Value := Long_Float (C_Strtod (Text, Last'Address));
      Used := Interfaces.C.Strings.Strlen (Text) - Interfaces.C.Strings.Strlen (Last);
      Interfaces.C.Strings.Free (Text);
      if Used /= Interfaces.C.size_t (Field'Length) then
         raise Fixture_Error with "bad number: " & Field;
      end if;
      Present := True;
   end Parse_Float;

   function Within (Y, O, K, Eps, Scale : Long_Float) return Boolean is
      Err : constant Long_Float := abs (Y - O);
   begin
      return Err <= K * Eps * Scale;
   end Within;

   function Same_Bits (A, B : Long_Float) return Boolean
   is (Ricemath_Chem_Props.Libm.To_Bits (A)
       = Ricemath_Chem_Props.Libm.To_Bits (B));

   function Error_Matches
     (Want : String; Got_Invalid : Boolean; Got_Name : String) return Boolean
   is
      Prefix : constant String := "InvalidInput:";
   begin
      if Want'Length >= Prefix'Length
        and then Want (Want'First .. Want'First + Prefix'Length - 1) = Prefix
      then
         return
           Got_Invalid
           and then Got_Name = Want (Want'First + Prefix'Length .. Want'Last);
      end if;
      return not Got_Invalid;
   end Error_Matches;

end Fixture;
