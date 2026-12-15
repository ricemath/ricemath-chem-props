with Ada.Characters.Handling;
with Ada.Text_IO;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   function Image (N : Natural) return String is
      Text : constant String := N'Image;
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   --  Split a line at the tab characters. An empty field stays empty.
   function Split (Line : String; Sep : Character) return String_Vectors.Vector
   is
      Result : String_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Have   : Boolean := False;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with Path & ": cannot open the file";
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : String_Vectors.Vector;
         begin
            Number := Number + 1;
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Fields := Split (Line, ASCII.HT);
               if not Have then
                  Result.Columns := Fields;
                  Have := True;
               elsif Fields.Length /= Result.Columns.Length then
                  Ada.Text_IO.Close (File);
                  raise Fixture_Error
                    with
                      Path
                      & ":"
                      & Image (Number)
                      & ": got "
                      & Image (Natural (Fields.Length))
                      & " fields, want "
                      & Image (Natural (Result.Columns.Length));
               else
                  Result.Rows.Append (Fields);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Have then
         raise Fixture_Error with Path & ": header missing";
      end if;
      return Result;
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function To_Float (Field : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Field);
      Zero  : constant Long_Float := Long_Float'Value ("0.0");
   begin
      if Lower = "nan" then
         return Zero / Zero;
      elsif Lower = "inf" or else Lower = "+inf" then
         return Long_Float'Last * Long_Float'Value ("2.0");
      elsif Lower = "-inf" then
         return -(Long_Float'Last * Long_Float'Value ("2.0"));
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Field & """";
   end To_Float;

   function Is_Absent (Field : String) return Boolean
   is (Field = "-");

   function To_List (Field : String) return Float_Array is
   begin
      if Is_Absent (Field) then
         return [1 .. 0 => 0.0];
      end if;
      declare
         Parts  : constant String_Vectors.Vector := Split (Field, ',');
         Result : Float_Array (1 .. Natural (Parts.Length));
      begin
         for I in Result'Range loop
            Result (I) := To_Float (Parts (I));
         end loop;
         return Result;
      end;
   end To_List;

end Fixture_Reader;
