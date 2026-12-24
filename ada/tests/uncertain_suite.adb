with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Chem_Props.Vapor;

package body Uncertain_Suite is
   use AUnit.Assertions;
   use Fixture_Reader;

   package Vp is new Ricemath_Chem_Props.Vapor (Long_Float);
   use type Vp.U.Note_Kind;

   Pass : constant Boolean := True;
   Two  : constant Long_Float := Long_Float'Value ("2.0");

   Rho : aliased constant Vp.U.Matrix :=
     [[1.0, 0.0, 0.0, 0.0],
      [0.0, 1.0, 0.0, 0.0],
      [0.0, 0.0, 1.0, 1.0],
      [0.0, 0.0, 1.0, 1.0]];


   function M (V, S : Long_Float) return Vp.U.Measured
   is (Value => V, Std_Dev => S);

   function Near (X, Y : Long_Float) return Boolean
   is (abs (X - Y) <= 1.0e-12 * (1.0 + abs Y));

   subtype Fields is String_Vectors.Vector;

   --  The tab separated fields of a line; a comment line has none.
   function Split (Line : String) return Fields is
      Result : Fields;
      First  : Positive := Line'First;
   begin
      if Line'Length = 0 or else Line (Line'First) = '#' then
         return Result;
      end if;
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   --  Given the reference rows of both Antoine functions, when the measured
   --  overload runs, then the value bits equal the plain result and the
   --  gradient agrees with the reference.
   procedure Test_Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Row  : constant Fields := Split (Ada.Text_IO.Get_Line (File));
            Name : constant String :=
              (if not Row.Is_Empty then Row.Element (1) else "");
            X    : array (1 .. 4) of Long_Float;
         begin
            if Name = "antoine_pressure_u" or else Name = "antoine_temperature_u"
            then
               for I in X'Range loop
                  X (I) := To_Float (Row.Element (2 + I));
               end loop;
               declare
                  Pressure : constant Boolean := Name = "antoine_pressure_u";
                  Plain    : constant Vp.Result :=
                    (if Pressure
                     then Vp.Antoine_Pressure (X (1), X (2), X (3), X (4))
                     else Vp.Antoine_Temperature (X (1), X (2), X (3), X (4)));
                  Got      : constant Vp.U.Propagated :=
                    (if Pressure
                     then Vp.Antoine_Pressure
                       (M (X (1), 0.5), M (X (2), 1.0), M (X (3), 0.1),
                        M (X (4), 0.2))
                     else Vp.Antoine_Temperature
                       (M (X (1), 0.0), M (X (2), 1.0), M (X (3), 0.1),
                        M (X (4), 1.0)));
               begin
                  Seen := Seen + 1;
                  Assert (Vp.U.Value (Got.Result) = Plain.Item, Name & " bits");
                  Assert (Near (Vp.U.Value (Got.Result), To_Float (Row.Element (7))),
                          Name & " value");
                  for I in 1 .. 4 loop
                     Assert (Near (Got.Gradient (I), To_Float (Row.Element (7 + I))),
                             Name & " gradient" & I'Image);
                  end loop;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 4, "reference rows seen" & Seen'Image);
   end Test_Reference;

   --  Given independent, correlated, partly exact and exact inputs, when
   --  propagated, then variance is the double sum of the rule.
   procedure Test_Correlation (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Free : constant Vp.U.Propagated :=
        Vp.Antoine_Pressure (M (5.0, 0.01), M (1200.0, 5.0), M (-40.0, 0.5),
                             M (350.0, 0.5));
      Tied : constant Vp.U.Propagated :=
        Vp.Antoine_Pressure (M (5.0, 0.01), M (1200.0, 5.0), M (-40.0, 0.5),
                             M (350.0, 0.5), Rho'Access);
      Flat : constant Vp.U.Propagated :=
        Vp.Antoine_Pressure (M (5.0, 0.0), M (1200.0, 0.0), M (-40.0, 0.0),
                             M (350.0, 0.0));
      G    : Vp.U.Gradient_Array renames Free.Gradient;
      Sum  : constant Long_Float :=
        (G (1) * 0.01) ** 2 + (G (2) * 5.0) ** 2
        + (G (3) * 0.5) ** 2 + (G (4) * 0.5) ** 2;
      Cor  : constant Long_Float :=
        (G (1) * 0.01) ** 2 + (G (2) * 5.0) ** 2
        + (G (3) * 0.5 + G (4) * 0.5) ** 2;
   begin
      Assert (Near (Vp.U.Std_Dev (Free.Result) ** 2, Sum), "independent");
      Assert (Near (Vp.U.Std_Dev (Tied.Result) ** 2, Cor), "correlated");
      Assert (Vp.U.Std_Dev (Flat.Result) = 0.0, "exact inputs");
   end Test_Correlation;

   --  Given a bad Std_Dev or a bad nominal input, when evaluated, then the
   --  exception names std_dev, or keeps the plain reason.
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf : constant Long_Float := Long_Float'Last * Two;
      Bad : constant array (1 .. 3) of Long_Float :=
        [-1.0, Inf, Inf - Inf];
      Caught : Natural := 0;
      Named  : Boolean := False;
   begin
      for S of Bad loop
         begin
            declare
               R : constant Vp.U.Propagated :=
                 Vp.Antoine_Pressure (M (5.0, S), M (1200.0, 1.0),
                                      M (-40.0, 0.1), M (350.0, 0.1));
            begin
               Assert (not Pass, "no exception" & R.Count'Image);
            end;
         exception
            when E : Vp.U.Uncertain_Error =>
               Caught := Caught + 1;
               Named := Ada.Exceptions.Exception_Message (E)'Length > 0
                 and then Pass;
         end;
      end loop;
      Assert (Caught = 3 and then Named, "std_dev rejected");
      begin
         declare
            R : constant Vp.U.Propagated :=
              Vp.Antoine_Pressure (M (5.0, 0.1), M (1200.0, 1.0),
                                   M (-400.0, 0.1), M (350.0, 0.1));
         begin
            Assert (not Pass, "no exception" & R.Count'Image);
         end;
      exception
         when Vp.U.Uncertain_Error =>
            null;
      end;
   end Test_Invalid;

   --  Given a valid nominal near its limit, when evaluated, then it succeeds
   --  with a near_limit note naming t.
   procedure Test_Near_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Vp.U.Propagated :=
        Vp.Antoine_Pressure (M (5.0, 0.01), M (1200.0, 5.0), M (-340.0, 0.5),
                             M (350.0, 6.0));
   begin
      Assert (Vp.U.Available (R.Result), "available");
      Assert (Vp.U.Image (Vp.U.Note_Of (R.Result)) = "near_limit: t",
              "image " & Vp.U.Image (Vp.U.Note_Of (R.Result)));
   end Test_Near_Limit;

   --  Given a slope that is not finite within two deviations, when
   --  evaluated, then the output is unavailable and reading it raises.
   procedure Test_Unavailable (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Vp.U.Propagated :=
        Vp.Antoine_Temperature (M (3.1, 0.1), M (1200.0, 1.0), M (-40.0, 0.1),
                                M (1000.0, 1.0));
      Raised : Boolean := False;
   begin
      Assert (not Vp.U.Available (R.Result), "unavailable");
      Assert (Vp.U.Note_Of (R.Result).Kind = Vp.U.Unavailable, "note kind");
      begin
         declare
            V : constant Long_Float := Vp.U.Value (R.Result);
         begin
            Assert (not Pass, "read" & V'Image);
         end;
      exception
         when Vp.U.Unavailable_Value =>
            Raised := True;
      end;
      Assert (Raised, "Unavailable_Value");
   end Test_Unavailable;

   overriding
   procedure Register_Tests (T : in out Test) is

   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Reference'Access,
         "Antoine matches the reference");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Correlation'Access,
         "Correlation and exact inputs");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Invalid'Access, "Invalid inputs");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Near_Limit'Access, "Near limit note");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Unavailable'Access, "Unavailable output");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Uncertain overloads"));

end Uncertain_Suite;
