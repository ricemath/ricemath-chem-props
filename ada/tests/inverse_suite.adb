with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Chem_Props.Inverse;
with Ricemath_Chem_Props.Mixture;

package body Inverse_Suite is
   use AUnit.Assertions;
   use Ricemath_Chem_Props;
   use Fixture_Reader;

   Inverse_Rows : constant := 48;
   Mixture_Rows : constant := 14;

   --  The fields of a line that are separated by one tab.
   function Tab_Fields (Line : String) return String_Vectors.Vector is
      Result : String_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Line (Start .. Line'Last));
      return Result;
   end Tab_Fields;

   --  The numbers of a field that are separated by spaces.
   function Numbers (Field : String) return Float_Array is
      Count : Natural := 0;
      Start : Positive := Field'First;
      List  : Float_Array (1 .. Field'Length + 1);
   begin
      for I in Field'First .. Field'Last + 1 loop
         if I > Field'Last or else Field (I) = ' ' then
            if I > Start then
               Count := Count + 1;
               List (Count) := To_Float (Field (Start .. I - 1));
            end if;
            Start := I + 1;
         end if;
      end loop;
      return List (1 .. Count);
   end Numbers;

   function Rows (Path : String) return Row_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Row_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Result.Append (Tab_Fields (Line));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Rows;

   generic
      type Real is digits <>;
   procedure Replay_Inverse (Tolerance : Long_Float; Count : out Natural);

   procedure Replay_Inverse (Tolerance : Long_Float; Count : out Natural) is
      package Iv is new Ricemath_Chem_Props.Inverse (Real);
   begin
      Count := 0;
      for Row of Rows ("tests/data/inverse.tsv") loop
         declare
            Name : constant String := Row (1);
            P    : constant Float_Array := Numbers (Row (2));
            Want : constant Long_Float := Numbers (Row (3)) (1);
            Y    : constant Real := Real (Numbers (Row (4)) (1));
            Lo   : constant Real := Real (Numbers (Row (5)) (1));
            Hi   : constant Real := Real (Numbers (Row (6)) (1));
            C4   : constant Iv.Coefficients_4 :=
              [for I in 1 .. 4 => Real (P (I))];
            C5   : constant Iv.Coefficients_5 :=
              [for I in 1 .. 5 => (if I <= P'Last then Real (P (I)) else 0.0)];
            Tc   : constant Real := Real (P (P'Last - 1));
            Pc   : constant Real := Real (P (P'Last));
            R    : constant Iv.Result :=
              (if Name = "wagner_temperature"
               then Iv.Wagner_Temperature (C4, Tc, Pc, Y, Lo, Hi)
               elsif Name = "wagner36_temperature"
               then Iv.Wagner36_Temperature (C4, Tc, Pc, Y, Lo, Hi)
               elsif Name = "dippr_100_temperature"
               then Iv.Dippr_100_Temperature (C5, Y, Lo, Hi)
               elsif Name = "dippr_101_temperature"
               then Iv.Dippr_101_Temperature (C5, Y, Lo, Hi)
               elsif Name = "dippr_102_temperature"
               then Iv.Dippr_102_Temperature (C4, Y, Lo, Hi)
               elsif Name = "dippr_104_temperature"
               then Iv.Dippr_104_Temperature (C5, Y, Lo, Hi)
               elsif Name = "dippr_105_temperature"
               then Iv.Dippr_105_Temperature (C4, Y, Lo, Hi)
               elsif Name = "dippr_106_temperature"
               then Iv.Dippr_106_Temperature (C5, Real (P (6)), Y, Lo, Hi)
               else Iv.Dippr_107_Temperature (C5, Y, Lo, Hi));
         begin
            Count := Count + 1;
            Assert (R.Ok, Name & " gave no value");
            Assert
              (abs (Long_Float (R.Item) - Want) <= Tolerance * abs (Want),
               Name & " differs from the reference row");
         end;
      end loop;
   end Replay_Inverse;

   procedure Replay_Long is new Replay_Inverse (Long_Float);
   procedure Replay_Float is new Replay_Inverse (Float);

   procedure Test_Inverse_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Count : Natural;
   begin
      Replay_Long (1.0e-8, Count);
      Assert (Count = Inverse_Rows, "inverse row count");
      Replay_Float (1.0e-4, Count);
      Assert (Count = Inverse_Rows, "inverse row count (Float)");
   end Test_Inverse_Rows;

   procedure Test_Inverse_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package Iv is new Ricemath_Chem_Props.Inverse (Long_Float);
      C : constant Iv.Coefficients_5 := [1.0, 2.0, 3.0, 4.0, 5.0];
      function Named (R : Iv.Result; Name : String) return Boolean
      is (not R.Ok and then R.Kind = Invalid_Input and then R.Err.Name = Name);
   begin
      Assert
        (Named (Iv.Dippr_100_Temperature (C, 1.0, 400.0, 300.0), "t_hi"),
         "t_hi not above t_lo");
      Assert
        (Named (Iv.Dippr_100_Temperature (C, 1.0, 0.0, 300.0), "t_lo"),
         "t_lo not positive");
      Assert
        (Named
           (Iv.Dippr_106_Temperature (C, 300.0, 1.0, 200.0, 400.0), "t_hi"),
         "t_hi above tc");
      Assert
        (Named (Iv.Dippr_106_Temperature (C, -1.0, 1.0, 200.0, 400.0), "tc"),
         "tc not positive");
      Assert
        (Named
           (Iv.Wagner_Temperature
              ([1.0, 1.0, 1.0, 1.0], 500.0, 1.0e6, -1.0, 300.0, 400.0),
            "p"),
         "p not positive");
      declare
         R : constant Iv.Result :=
           Iv.Dippr_100_Temperature (C, 1.0e30, 300.0, 400.0);
      begin
         Assert
           (not R.Ok and then R.Kind = No_Value,
            "target outside the range gives No_Value");
      end;
   end Test_Inverse_Errors;

   procedure Test_Mixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package Mx is new Ricemath_Chem_Props.Mixture (Long_Float);
      Count : Natural := 0;
   begin
      for Row of Rows ("tests/data/mixture.tsv") loop
         declare
            Name : constant String := Row (1);
            A    : constant Float_Array := Numbers (Row (2));
            B    : constant Float_Array := Numbers (Row (3));
            K    : constant Float_Array :=
              (if Row (4) = "-" then [1 .. 0 => 0.0] else Numbers (Row (4)));
            Want : constant Long_Float := Numbers (Row (5)) (1);
            VA   : constant Mx.Vector := [for X of A => X];
            VB   : constant Mx.Vector := [for X of B => X];
            R    : constant Mx.Result :=
              (if Name = "kay_tc"
               then Mx.Kay_Tc (VA, VB)
               elsif Name = "kay_pc"
               then Mx.Kay_Pc (VA, VB)
               elsif Name = "kay_omega"
               then Mx.Kay_Omega (VA, VB)
               elsif Name = "lorentz_sigma"
               then Mx.Lorentz_Sigma (A (1), B (1))
               else Mx.Berthelot_Epsilon (A (1), B (1), K (1)));
         begin
            Count := Count + 1;
            Assert (R.Ok, Name & " gave no value");
            Assert
              (abs (R.Item - Want) <= 1.0e-12 * abs (Want),
               Name & " differs from the reference row");
         end;
      end loop;
      Assert (Count >= Mixture_Rows, "mixture row count");
   end Test_Mixture_Rows;

   procedure Test_Mixture_Errors (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package Mx is new Ricemath_Chem_Props.Mixture (Long_Float);
      function Named (R : Mx.Result; Name : String) return Boolean
      is (not R.Ok and then R.Kind = Invalid_Input and then R.Err.Name = Name);
   begin
      Assert (Named (Mx.Kay_Tc ([0.5, 0.4], [300.0, 400.0]), "x"), "sum");
      Assert (Named (Mx.Kay_Tc ([1.0], [300.0, 400.0]), "x"), "length");
      Assert (Named (Mx.Kay_Tc ([1.0], [-300.0]), "tc"), "tc");
      Assert (Mx.Kay_Omega ([1.0], [-0.3]).Ok, "omega may be negative");
      Assert (Named (Mx.Lorentz_Sigma (0.0, 1.0), "sigma_i"), "sigma_i");
      Assert (Named (Mx.Berthelot_Epsilon (1.0, 1.0, 1.0), "k_ij"), "k_ij");
      Assert (Named (Mx.Berthelot_Epsilon (-1.0, 1.0, 0.0), "eps_i"), "eps_i");
   end Test_Mixture_Errors;

   overriding
   procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Inverse_Rows'Access, "inverse reference rows");
      Register_Routine (T, Test_Inverse_Errors'Access, "inverse errors");
      Register_Routine (T, Test_Mixture_Rows'Access, "mixture reference rows");
      Register_Routine (T, Test_Mixture_Errors'Access, "mixture errors");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Inverse and mixture");
   end Name;

end Inverse_Suite;
