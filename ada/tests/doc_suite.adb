with Ada.Characters.Latin_1;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Chem_Example;

package body Doc_Suite is

   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   LF : constant Character := Ada.Characters.Latin_1.LF;

   Doc_Path    : constant String := "docs/ada.md";
   Source_Path : constant String := "ada/examples/chem_example.adb";

   --  The whole text of a file; each line ends with LF.
   function Read_File (Path : String) return String is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Result);
   end Read_File;

   --  The line that starts at From; Next is the start of the next line.
   procedure Next_Line
     (Text : String; From : Positive; Last : out Natural; Next : out Positive)
   is
      Stop : Natural := From;
   begin
      while Stop <= Text'Last and then Text (Stop) /= LF loop
         Stop := Stop + 1;
      end loop;
      Last := Stop - 1;
      Next := Stop + 1;
   end Next_Line;

   --  The lines after the line Opening, up to the closing fence.
   function Block (Doc : String; Opening : String) return String is
      Start  : Positive := Doc'First;
      Last   : Natural;
      Next   : Positive;
      Inside : Boolean := False;
      Result : Unbounded_String;
   begin
      while Start <= Doc'Last loop
         Next_Line (Doc, Start, Last, Next);
         declare
            Line : constant String := Doc (Start .. Last);
         begin
            if Inside and then Line = "```" then
               return To_String (Result);
            elsif Inside then
               Append (Result, Line & LF);
            elsif Line = Opening then
               Inside := True;
            end if;
         end;
         Start := Next;
      end loop;
      return "";
   end Block;

   --  The number of the first line that differs, or 0 when equal.
   function First_Difference (Expected, Actual : String) return Natural is
      E_Start : Positive := Expected'First;
      A_Start : Positive := Actual'First;
      Count   : Natural := 0;
   begin
      while E_Start <= Expected'Last or else A_Start <= Actual'Last loop
         Count := Count + 1;
         if E_Start > Expected'Last or else A_Start > Actual'Last then
            return Count;
         end if;
         declare
            E_Last : Natural;
            A_Last : Natural;
            E_Next : Positive;
            A_Next : Positive;
         begin
            Next_Line (Expected, E_Start, E_Last, E_Next);
            Next_Line (Actual, A_Start, A_Last, A_Next);
            if Expected (E_Start .. E_Last) /= Actual (A_Start .. A_Last) then
               return Count;
            end if;
            E_Start := E_Next;
            A_Start := A_Next;
         end;
      end loop;
      return 0;
   end First_Difference;

   --  Given the example source and output of docs/ada.md, when they are
   --  compared with the file and the program, then they are equal.
   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc    : constant String := Read_File (Doc_Path);
      Code   : constant String := Block (Doc, "```ada example-source");
      Output : constant String := Block (Doc, "```text example-output");
      Code_Line : constant Natural :=
        First_Difference (Read_File (Source_Path), Code);
      Out_Line  : constant Natural :=
        First_Difference (Chem_Example.Report, Output);
   begin
      Assert (Code'Length > 0, Doc_Path & ": no example-source block");
      Assert
        (Code_Line = 0,
         Doc_Path & ": example source differs at line"
         & Natural'Image (Code_Line));
      Assert
        (Out_Line = 0,
         Doc_Path & ": example output differs at line"
         & Natural'Image (Out_Line));
   end Test_Example;

   --  Given one changed output line, when the lines are compared, then the
   --  difference is found and its line number is named.
   procedure Test_Changed_Line (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Report  : constant String := Chem_Example.Report;
      Changed : String := Report;
      Index   : constant Positive :=
        Ada.Strings.Fixed.Index (Report, "joback_tb");
   begin
      Changed (Index) := 'J';
      Assert (First_Difference (Report, Report) = 0, "equal text");
      Assert (First_Difference (Report, Changed) = 2, "changed line 2");
      Assert (First_Difference (Report, Report & "x" & LF) = 5, "extra line");
   end Test_Changed_Line;

   --  The name of a function that a spec line declares, or "".
   function Declared (Line : String) return String is
      Prefix : constant String := "   function ";
      Stop   : Natural;
   begin
      if Line'Length <= Prefix'Length
        or else Line (Line'First .. Line'First + Prefix'Length - 1) /= Prefix
      then
         return "";
      end if;
      Stop := Line'First + Prefix'Length;
      while Stop <= Line'Last
        and then Line (Stop) not in ' ' | '(' | ';'
      loop
         Stop := Stop + 1;
      end loop;
      return Line (Line'First + Prefix'Length .. Stop - 1);
   end Declared;

   procedure Check_Part (Text, Name, Part : String) is
   begin
      Assert
        (Ada.Strings.Fixed.Index (Text, Part) > 0,
         Doc_Path & ": section " & Name & " has no " & Part);
   end Check_Part;

   --  A section of the page: its header line has the name, and the text up
   --  to the next header has the four parts.
   procedure Check_Section (Doc, Name : String) is
      Header : constant String := "### " & Name;
      Start  : constant Natural := Ada.Strings.Fixed.Index (Doc, Header & LF);
      Stop   : Natural;
   begin
      Assert (Start > 0, Doc_Path & ": no section for " & Name);
      Stop :=
        Ada.Strings.Fixed.Index (Doc (Start + 1 .. Doc'Last), LF & "##");
      if Stop = 0 then
         Stop := Doc'Last;
      end if;
      declare
         Body_Text : constant String := Doc (Start .. Stop);
      begin
         Check_Part (Body_Text, Name, "**Call:**");
         Check_Part (Body_Text, Name, "**Units:**");
         Check_Part (Body_Text, Name, "**Errors:**");
         Check_Part (Body_Text, Name, "**Example:**");
      end;
   end Check_Section;

   --  Given the specs of the Ada units, when each public function is looked
   --  up, then docs/ada.md has a section for it. The Compound access
   --  functions are named in the text of the compound section.
   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc    : constant String := Read_File (Doc_Path);
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Total  : Natural := 0;
   begin
      Ada.Directories.Start_Search
        (Search, "ada/src", "ricemath_chem_props-*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            Path : constant String := Ada.Directories.Full_Name (Item);
            Unit : constant String := Ada.Directories.Simple_Name (Item);
            File : Ada.Text_IO.File_Type;
         begin
            --  The uncertainty unit has its own section of the page.
            if Unit /= "ricemath_chem_props-libm.ads"
              and then Unit /= "ricemath_chem_props-uncertain.ads"
            then
               Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
               while not Ada.Text_IO.End_Of_File (File) loop
                  declare
                     Name : constant String :=
                       Declared (Ada.Text_IO.Get_Line (File));
                  begin
                     if Name'Length > 0 then
                        Total := Total + 1;
                        if Unit = "ricemath_chem_props-compound.ads" then
                           Assert
                             (Ada.Strings.Fixed.Index (Doc, Name) > 0,
                              Doc_Path & ": " & Name & " is not named");
                        else
                           Check_Section (Doc, Name);
                        end if;
                     end if;
                  end;
               end loop;
               Ada.Text_IO.Close (File);
            end if;
         end;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Total > 50, "the scan found the functions");
   end Test_Functions;

   overriding
   procedure Register_Tests (T : in out Test) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Example'Access, "docs/ada.md example equals the program");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Changed_Line'Access, "a changed output line is named");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Functions'Access, "each public function is in docs/ada.md");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Ada user page"));
end Doc_Suite;
