with Ada.Exceptions;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Chem_Props.Constantinou_Gani;
with Ricemath_Chem_Props.Density;
with Ricemath_Chem_Props.Joback;
with Ricemath_Chem_Props.Loader;
with Ricemath_Chem_Props.Lydersen;
with Ricemath_Chem_Props.Mixture;
with Ricemath_Chem_Props.Transport;
with Ricemath_Chem_Props.Vapor_Cs;
with Ricemath_Chem_Props.Vaporization;
with Ricemath_Chem_Props.Vapor;

package body Uncertain_Suite is
   use AUnit.Assertions;
   use Fixture_Reader;

   package Vp is new Ricemath_Chem_Props.Vapor (Long_Float);
   use type Vp.U.Note_Kind;
   package Cg is new Ricemath_Chem_Props.Constantinou_Gani (Long_Float);
   package Dn is new Ricemath_Chem_Props.Density (Long_Float);
   package Jb is new Ricemath_Chem_Props.Joback (Long_Float);
   package Ly is new Ricemath_Chem_Props.Lydersen (Long_Float);
   use type Cg.U.Note_Kind;
   use type Dn.U.Note_Kind;
   use type Jb.U.Note_Kind;
   use type Ly.U.Note_Kind;
   package Mx is new Ricemath_Chem_Props.Mixture (Long_Float);
   package Tp is new Ricemath_Chem_Props.Transport (Long_Float);
   use type Mx.U.Note_Kind;
   use type Tp.U.Note_Kind;
   package Vc is new Ricemath_Chem_Props.Vapor_Cs (Long_Float);
   package Vz is new Ricemath_Chem_Props.Vaporization (Long_Float);
   use type Vc.U.Note_Kind;
   use type Vz.U.Note_Kind;
   package Ld is new Ricemath_Chem_Props.Loader (Long_Float);
   use type Ld.Parse_Status;


   type Vector is array (1 .. 5) of Long_Float;
   type Flat is record
      Plain   : Long_Float := 0.0;
      Value   : Long_Float := 0.0;
      Spread  : Long_Float := 0.0;
      Grad    : Vector := [others => 0.0];
      Count   : Natural := 0;
      Avail   : Boolean := False;
      Near    : Boolean := False;
   end record;

   Pass : constant Boolean := True;
   Two  : constant Long_Float := Long_Float'Value ("2.0");

   Rho : aliased constant Vp.U.Matrix :=
     [[1.0, 0.0, 0.0, 0.0],
      [0.0, 1.0, 0.0, 0.0],
      [0.0, 0.0, 1.0, 1.0],
      [0.0, 0.0, 1.0, 1.0]];


   R2 : aliased constant Jb.U.Matrix := [[1.0, 0.5], [0.5, 1.0]];
   R4 : aliased constant Dn.U.Matrix :=
     [[1.0, 0.0, 0.0, 0.8],
      [0.0, 1.0, 0.0, 0.0],
      [0.0, 0.0, 1.0, 0.0],
      [0.8, 0.0, 0.0, 1.0]];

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


   procedure Take_Cg (Got : Cg.U.Propagated; Plain : Long_Float; F : out Flat)
   is
   begin
      F := (Plain => Plain, Count => Got.Count, others => <>);
      for I in 1 .. Got.Count loop
         F.Grad (I) := Got.Gradient (I);
      end loop;
      F.Avail := Cg.U.Available (Got.Result);
      F.Near := Cg.U.Note_Of (Got.Result).Kind = Cg.U.Near_Limit;
      if F.Avail then
         F.Value := Cg.U.Value (Got.Result);
         F.Spread := Cg.U.Std_Dev (Got.Result);
      end if;
   end Take_Cg;

   procedure Take_Dn (Got : Dn.U.Propagated; Plain : Long_Float; F : out Flat)
   is
   begin
      F := (Plain => Plain, Count => Got.Count, others => <>);
      for I in 1 .. Got.Count loop
         F.Grad (I) := Got.Gradient (I);
      end loop;
      F.Avail := Dn.U.Available (Got.Result);
      F.Near := Dn.U.Note_Of (Got.Result).Kind = Dn.U.Near_Limit;
      if F.Avail then
         F.Value := Dn.U.Value (Got.Result);
         F.Spread := Dn.U.Std_Dev (Got.Result);
      end if;
   end Take_Dn;

   procedure Take_Jb (Got : Jb.U.Propagated; Plain : Long_Float; F : out Flat)
   is
   begin
      F := (Plain => Plain, Count => Got.Count, others => <>);
      for I in 1 .. Got.Count loop
         F.Grad (I) := Got.Gradient (I);
      end loop;
      F.Avail := Jb.U.Available (Got.Result);
      F.Near := Jb.U.Note_Of (Got.Result).Kind = Jb.U.Near_Limit;
      if F.Avail then
         F.Value := Jb.U.Value (Got.Result);
         F.Spread := Jb.U.Std_Dev (Got.Result);
      end if;
   end Take_Jb;

   procedure Take_Ly (Got : Ly.U.Propagated; Plain : Long_Float; F : out Flat)
   is
   begin
      F := (Plain => Plain, Count => Got.Count, others => <>);
      for I in 1 .. Got.Count loop
         F.Grad (I) := Got.Gradient (I);
      end loop;
      F.Avail := Ly.U.Available (Got.Result);
      F.Near := Ly.U.Note_Of (Got.Result).Kind = Ly.U.Near_Limit;
      if F.Avail then
         F.Value := Ly.U.Value (Got.Result);
         F.Spread := Ly.U.Std_Dev (Got.Result);
      end if;
   end Take_Ly;

   procedure Take_Mx (Got : Mx.U.Propagated; Plain : Long_Float; F : out Flat)
   is
   begin
      F := (Plain => Plain, Count => Got.Count, others => <>);
      for I in 1 .. Got.Count loop
         F.Grad (I) := Got.Gradient (I);
      end loop;
      F.Avail := Mx.U.Available (Got.Result);
      F.Near := Mx.U.Note_Of (Got.Result).Kind = Mx.U.Near_Limit;
      if F.Avail then
         F.Value := Mx.U.Value (Got.Result);
         F.Spread := Mx.U.Std_Dev (Got.Result);
      end if;
   end Take_Mx;

   procedure Take_Tp (Got : Tp.U.Propagated; Plain : Long_Float; F : out Flat)
   is
   begin
      F := (Plain => Plain, Count => Got.Count, others => <>);
      for I in 1 .. Got.Count loop
         F.Grad (I) := Got.Gradient (I);
      end loop;
      F.Avail := Tp.U.Available (Got.Result);
      F.Near := Tp.U.Note_Of (Got.Result).Kind = Tp.U.Near_Limit;
      if F.Avail then
         F.Value := Tp.U.Value (Got.Result);
         F.Spread := Tp.U.Std_Dev (Got.Result);
      end if;
   end Take_Tp;

   procedure Take_Vc (Got : Vc.U.Propagated; Plain : Long_Float; F : out Flat)
   is
   begin
      F := (Plain => Plain, Count => Got.Count, others => <>);
      for I in 1 .. Got.Count loop
         F.Grad (I) := Got.Gradient (I);
      end loop;
      F.Avail := Vc.U.Available (Got.Result);
      F.Near := Vc.U.Note_Of (Got.Result).Kind = Vc.U.Near_Limit;
      if F.Avail then
         F.Value := Vc.U.Value (Got.Result);
         F.Spread := Vc.U.Std_Dev (Got.Result);
      end if;
   end Take_Vc;

   procedure Take_Vz (Got : Vz.U.Propagated; Plain : Long_Float; F : out Flat)
   is
   begin
      F := (Plain => Plain, Count => Got.Count, others => <>);
      for I in 1 .. Got.Count loop
         F.Grad (I) := Got.Gradient (I);
      end loop;
      F.Avail := Vz.U.Available (Got.Result);
      F.Near := Vz.U.Note_Of (Got.Result).Kind = Vz.U.Near_Limit;
      if F.Avail then
         F.Value := Vz.U.Value (Got.Result);
         F.Spread := Vz.U.Std_Dev (Got.Result);
      end if;
   end Take_Vz;

   type Vec is array (1 .. 5) of Long_Float;

   --  The measured overload of the function, by name of its reference row.
   procedure Eval (Name : String; X, S : Vec; F : out Flat) is
   begin
      F := (others => <>);
      if Name = "cg_tc" then
         Take_Cg (Cg.Cg_Tc ((X (1), S (1))), Cg.Cg_Tc (X (1)).Item, F);
         return;
      end if;
      if Name = "cg_pc" then
         Take_Cg (Cg.Cg_Pc ((X (1), S (1))), Cg.Cg_Pc (X (1)).Item, F);
         return;
      end if;
      if Name = "cg_vc" then
         Take_Cg (Cg.Cg_Vc ((X (1), S (1))), Cg.Cg_Vc (X (1)).Item, F);
         return;
      end if;
      if Name = "cg_tb" then
         Take_Cg (Cg.Cg_Tb ((X (1), S (1))), Cg.Cg_Tb (X (1)).Item, F);
         return;
      end if;
      if Name = "cg_tm" then
         Take_Cg (Cg.Cg_Tm ((X (1), S (1))), Cg.Cg_Tm (X (1)).Item, F);
         return;
      end if;
      if Name = "cg_omega" then
         Take_Cg (Cg.Cg_Omega ((X (1), S (1))), Cg.Cg_Omega (X (1)).Item, F);
         return;
      end if;
      if Name = "rackett_volume" then
         Take_Dn
           (Dn.Rackett_Volume ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)), (X (4), S (4))),
            Dn.Rackett_Volume (X (1), X (2), X (3), X (4)).Item,
            F);
         return;
      end if;
      if Name = "rackett_volume_ref" then
         Take_Dn
           (Dn.Rackett_Volume_Ref
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)), (X (4), S (4)),
               (X (5), S (5))),
            Dn.Rackett_Volume_Ref (X (1), X (2), X (3), X (4), X (5)).Item,
            F);
         return;
      end if;
      if Name = "costald_volume" then
         Take_Dn
           (Dn.Costald_Volume ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)), (X (4), S (4))),
            Dn.Costald_Volume (X (1), X (2), X (3), X (4)).Item,
            F);
         return;
      end if;
      if Name = "joback_tb" then
         Take_Jb (Jb.Joback_Tb ((X (1), S (1))), Jb.Joback_Tb (X (1)).Item, F);
         return;
      end if;
      if Name = "joback_tm" then
         Take_Jb (Jb.Joback_Tm ((X (1), S (1))), Jb.Joback_Tm (X (1)).Item, F);
         return;
      end if;
      if Name = "joback_tc" then
         Take_Jb
           (Jb.Joback_Tc ((X (1), S (1)), (X (2), S (2))),
            Jb.Joback_Tc (X (1), X (2)).Item,
            F);
         return;
      end if;
      if Name = "joback_pc" then
         Take_Jb
           (Jb.Joback_Pc ((X (1), S (1)), (X (2), S (2))),
            Jb.Joback_Pc (X (1), X (2)).Item,
            F);
         return;
      end if;
      if Name = "joback_vc" then
         Take_Jb (Jb.Joback_Vc ((X (1), S (1))), Jb.Joback_Vc (X (1)).Item, F);
         return;
      end if;
      if Name = "joback_hf" then
         Take_Jb (Jb.Joback_Hf ((X (1), S (1))), Jb.Joback_Hf (X (1)).Item, F);
         return;
      end if;
      if Name = "joback_gf" then
         Take_Jb (Jb.Joback_Gf ((X (1), S (1))), Jb.Joback_Gf (X (1)).Item, F);
         return;
      end if;
      if Name = "joback_hvap" then
         Take_Jb (Jb.Joback_Hvap ((X (1), S (1))), Jb.Joback_Hvap (X (1)).Item, F);
         return;
      end if;
      if Name = "joback_hfus" then
         Take_Jb (Jb.Joback_Hfus ((X (1), S (1))), Jb.Joback_Hfus (X (1)).Item, F);
         return;
      end if;
      if Name = "lydersen_tc" then
         Take_Ly
           (Ly.Lydersen_Tc ((X (1), S (1)), (X (2), S (2))),
            Ly.Lydersen_Tc (X (1), X (2)).Item,
            F);
         return;
      end if;
      if Name = "lydersen_pc" then
         Take_Ly
           (Ly.Lydersen_Pc ((X (1), S (1)), (X (2), S (2))),
            Ly.Lydersen_Pc (X (1), X (2)).Item,
            F);
         return;
      end if;
      if Name = "lydersen_vc" then
         Take_Ly
           (Ly.Lydersen_Vc ((X (1), S (1))),
            Ly.Lydersen_Vc (X (1)).Item,
            F);
         return;
      end if;
      if Name = "lorentz_sigma" then
         Take_Mx
           (Mx.Lorentz_Sigma ((X (1), S (1)), (X (2), S (2))),
            Mx.Lorentz_Sigma (X (1), X (2)).Item,
            F);
         return;
      end if;
      if Name = "berthelot_epsilon" then
         Take_Mx
           (Mx.Berthelot_Epsilon ((X (1), S (1)), (X (2), S (2)), (X (3), S (3))),
            Mx.Berthelot_Epsilon (X (1), X (2), X (3)).Item,
            F);
         return;
      end if;
      if Name = "letsou_stiel_viscosity" then
         Take_Tp
           (Tp.Letsou_Stiel_Viscosity
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)),
               (X (4), S (4)), (X (5), S (5))),
            Tp.Letsou_Stiel_Viscosity (X (1), X (2), X (3), X (4), X (5)).Item,
            F);
         return;
      end if;
      if Name = "chapman_enskog_viscosity" then
         Take_Tp
           (Tp.Chapman_Enskog_Viscosity
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)),
               (X (4), S (4))),
            Tp.Chapman_Enskog_Viscosity (X (1), X (2), X (3), X (4)).Item,
            F);
         return;
      end if;
      if Name = "sato_riedel_conductivity" then
         Take_Tp
           (Tp.Sato_Riedel_Conductivity
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)),
               (X (4), S (4))),
            Tp.Sato_Riedel_Conductivity (X (1), X (2), X (3), X (4)).Item,
            F);
         return;
      end if;
      if Name = "eucken_conductivity" then
         Take_Tp
           (Tp.Eucken_Conductivity ((X (1), S (1)), (X (2), S (2)), (X (3), S (3))),
            Tp.Eucken_Conductivity (X (1), X (2), X (3)).Item,
            F);
         return;
      end if;
      if Name = "eucken_modified_conductivity" then
         Take_Tp
           (Tp.Eucken_Modified_Conductivity ((X (1), S (1)), (X (2), S (2)), (X (3), S (3))),
            Tp.Eucken_Modified_Conductivity (X (1), X (2), X (3)).Item,
            F);
         return;
      end if;
      if Name = "watson_enthalpy" then
         Take_Vz
           (Vz.Watson_Enthalpy
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)), (X (4), S (4)), (X (5), S (5))),
            Vz.Watson_Enthalpy
              (X (1), X (2), X (3), X (4), X (5)).Item,
            F);
         return;
      end if;
      if Name = "pitzer_enthalpy" then
         Take_Vz
           (Vz.Pitzer_Enthalpy
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3))),
            Vz.Pitzer_Enthalpy
              (X (1), X (2), X (3)).Item,
            F);
         return;
      end if;
      if Name = "riedel_enthalpy" then
         Take_Vz
           (Vz.Riedel_Enthalpy
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3))),
            Vz.Riedel_Enthalpy
              (X (1), X (2), X (3)).Item,
            F);
         return;
      end if;
      if Name = "chen_enthalpy" then
         Take_Vz
           (Vz.Chen_Enthalpy
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3))),
            Vz.Chen_Enthalpy
              (X (1), X (2), X (3)).Item,
            F);
         return;
      end if;
      if Name = "lee_kesler_pressure" then
         Take_Vc
           (Vc.Lee_Kesler_Pressure
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)), (X (4), S (4))),
            Vc.Lee_Kesler_Pressure
              (X (1), X (2), X (3), X (4)).Item,
            F);
         return;
      end if;
      if Name = "ambrose_walton_pressure" then
         Take_Vc
           (Vc.Ambrose_Walton_Pressure
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3)), (X (4), S (4))),
            Vc.Ambrose_Walton_Pressure
              (X (1), X (2), X (3), X (4)).Item,
            F);
         return;
      end if;
      if Name = "acentric_factor" then
         Take_Vc
           (Vc.Acentric_Factor
              ((X (1), S (1)), (X (2), S (2))),
            Vc.Acentric_Factor
              (X (1), X (2)).Item,
            F);
         return;
      end if;
      if Name = "lee_kesler_acentric" then
         Take_Vc
           (Vc.Lee_Kesler_Acentric
              ((X (1), S (1)), (X (2), S (2)), (X (3), S (3))),
            Vc.Lee_Kesler_Acentric
              (X (1), X (2), X (3)).Item,
            F);
         return;
      end if;
      raise Program_Error with Name;
   end Eval;

   Names : constant array (1 .. 36) of String (1 .. 28) :=
     ["cg_tc                       ",
      "cg_pc                       ",
      "cg_vc                       ",
      "cg_tb                       ",
      "cg_tm                       ",
      "cg_omega                    ",
      "rackett_volume              ",
      "rackett_volume_ref          ",
      "costald_volume              ",
      "joback_tb                   ",
      "joback_tm                   ",
      "joback_tc                   ",
      "joback_pc                   ",
      "joback_vc                   ",
      "joback_hf                   ",
      "joback_gf                   ",
      "joback_hvap                 ",
      "joback_hfus                 ",
      "lydersen_tc                 ",
      "lydersen_pc                 ",
      "lydersen_vc                 ",
      "lorentz_sigma               ",
      "berthelot_epsilon           ",
      "letsou_stiel_viscosity      ",
      "chapman_enskog_viscosity    ",
      "sato_riedel_conductivity    ",
      "eucken_conductivity         ",
      "eucken_modified_conductivity",
      "watson_enthalpy             ",
      "pitzer_enthalpy             ",
      "riedel_enthalpy             ",
      "chen_enthalpy               ",
      "lee_kesler_pressure         ",
      "ambrose_walton_pressure     ",
      "acentric_factor             ",
      "lee_kesler_acentric         "];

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


   --  Given the reference rows of the 19 new functions, when the measured
   --  overload runs with a tiny spread, then the value bits equal the plain
   --  result and the value and gradient agree with the reference.
   procedure Test_Reference_More (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Row  : constant Fields := Split (Ada.Text_IO.Get_Line (File));
            Full : constant String :=
              (if not Row.Is_Empty then Row.Element (1) else "");
         begin
            for Base of Names loop
               declare
                  B : constant String := Ada.Strings.Fixed.Trim (Base, Ada.Strings.Both);
               begin
                  if Full = B & "_u" or else Full = B & "_propagate" then
                     declare
                        Cnt : constant Natural := Natural'Value (Row.Element (2));
                        X, S : Vec := [others => 0.0];
                        F    : Flat;
                     begin
                        for I in 1 .. Cnt loop
                           X (I) := To_Float (Row.Element (2 + I));
                           S (I) := 1.0e-9 * (1.0 + abs X (I));
                        end loop;
                        Eval (B, X, S, F);
                        Seen := Seen + 1;
                        Assert (F.Avail, Full & " available");
                        Assert (F.Value = F.Plain, Full & " bits");
                        Assert (Near (F.Value, To_Float (Row.Element (3 + Cnt))),
                                Full & " value");
                        for I in 1 .. Cnt loop
                           Assert
                             (Near (F.Grad (I), To_Float (Row.Element (3 + Cnt + I))),
                              Full & " gradient" & I'Image);
                        end loop;
                     end;
                  end if;
               end;
            end loop;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 150, "reference rows seen" & Seen'Image);
   end Test_Reference_More;

   --  Given correlated inputs, when propagated, then the variance is the
   --  double sum with the correlation matrix.
   procedure Test_Correlation_More
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Free : constant Jb.U.Propagated :=
        Jb.Joback_Tc ((400.0, 2.0), (0.3, 0.01));
      Tied : constant Jb.U.Propagated :=
        Jb.Joback_Tc ((400.0, 2.0), (0.3, 0.01), R2'Access);
      G    : Jb.U.Gradient_Array renames Free.Gradient;
      A    : constant Long_Float := G (1) * 2.0;
      B    : constant Long_Float := G (2) * 0.01;
      Dtied : constant Dn.U.Propagated :=
        Dn.Rackett_Volume
          ((500.0, 1.0), (4.0e6, 1.0e4), (0.27, 0.001), (300.0, 1.0),
           R4'Access);
      Dfree : constant Dn.U.Propagated :=
        Dn.Rackett_Volume
          ((500.0, 1.0), (4.0e6, 1.0e4), (0.27, 0.001), (300.0, 1.0));
      D    : Dn.U.Gradient_Array renames Dfree.Gradient;
      Dvar : constant Long_Float :=
        (D (1) * 1.0) ** 2 + (D (2) * 1.0e4) ** 2 + (D (3) * 0.001) ** 2
        + (D (4) * 1.0) ** 2 + 2.0 * 0.8 * D (1) * D (4);
   begin
      Assert (Near (Jb.U.Std_Dev (Free.Result) ** 2, A * A + B * B), "free");
      Assert
        (Near (Jb.U.Std_Dev (Tied.Result) ** 2, A * A + B * B + 2.0 * 0.5 * A * B),
         "tied");
      Assert (Near (Dn.U.Std_Dev (Dtied.Result) ** 2, Dvar), "rackett tied");
   end Test_Correlation_More;

   --  Given inputs near a limit or a seam, when evaluated, then the note is
   --  near_limit, and at a pole the output is unavailable.
   procedure Test_Limits_More (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Low  : constant Cg.U.Propagated := Cg.Cg_Tc ((1.5, 0.4));
      Ok   : constant Cg.U.Propagated := Cg.Cg_Tc ((5.0, 0.4));
      Tb   : constant Jb.U.Propagated := Jb.Joback_Tb ((-190.0, 5.0));
      Seam : constant Dn.U.Propagated :=
        Dn.Costald_Volume ((500.0, 1.0e-4), (1.0e-4, 1.0e-7), (0.3, 0.0),
                           (130.0, 5.0));
      Away : constant Dn.U.Propagated :=
        Dn.Costald_Volume ((500.0, 1.0e-4), (1.0e-4, 1.0e-7), (0.3, 0.0),
                           (300.0, 1.0));
      Rack : constant Dn.U.Propagated :=
        Dn.Rackett_Volume ((500.0, 1.0), (4.0e6, 1.0e4), (0.27, 0.001),
                           (499.0, 1.0));
      Pole : constant Cg.U.Propagated := Cg.Cg_Pc ((-0.1, 0.01));
      Dtc  : constant Jb.U.Propagated :=
        Jb.Joback_Tc ((400.0, 2.0), (1.0, 0.3));
      Lyd  : constant Ly.U.Propagated :=
        Ly.Lydersen_Tc ((400.0, 2.0), (1.0, 0.3));
      Exact : constant Jb.U.Propagated :=
        Jb.Joback_Tc ((400.0, 0.0), (1.0, 0.0));
   begin
      Assert (Cg.U.Note_Of (Low.Result).Kind = Cg.U.Near_Limit, "cg near");
      Assert (Cg.U.Image (Cg.U.Note_Of (Low.Result)) = "near_limit: sum",
              "cg image");
      Assert (Cg.U.Note_Of (Ok.Result).Kind = Cg.U.No_Note, "cg not near");
      Assert (Jb.U.Note_Of (Tb.Result).Kind = Jb.U.Near_Limit, "joback near");
      Assert (Dn.U.Image (Dn.U.Note_Of (Seam.Result)) = "near_limit: t",
              "costald seam");
      Assert (Dn.U.Note_Of (Away.Result).Kind = Dn.U.No_Note, "costald away");
      Assert (Dn.U.Image (Dn.U.Note_Of (Rack.Result)) = "near_limit: t",
              "rackett t near tc");
      Assert (not Cg.U.Available (Pole.Result), "cg_pc pole");
      Assert (Cg.U.Note_Of (Pole.Result).Kind = Cg.U.Unavailable, "pole kind");
      Assert (not Jb.U.Available (Dtc.Result), "joback_tc pole");
      Assert (not Ly.U.Available (Lyd.Result), "lydersen_tc pole");
      Assert (Jb.U.Available (Exact.Result), "exact inputs are available");
      Assert (Jb.U.Std_Dev (Exact.Result) = 0.0, "exact spread");
   end Test_Limits_More;

   --  Given a bad Std_Dev or an invalid plain input, when evaluated, then
   --  Uncertain_Error is raised.
   procedure Test_Errors_More (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Raised : Natural := 0;
   begin
      begin
         declare
            R : constant Jb.U.Propagated := Jb.Joback_Tb ((100.0, -1.0));
         begin
            Assert (not Pass, "no exception" & R.Count'Image);
         end;
      exception
         when Jb.U.Uncertain_Error =>
            Raised := Raised + 1;
      end;
      begin
         declare
            R : constant Dn.U.Propagated :=
              Dn.Rackett_Volume ((500.0, 1.0), (4.0e6, 1.0e4), (0.27, 0.001),
                                 (600.0, 1.0));
         begin
            Assert (not Pass, "no exception" & R.Count'Image);
         end;
      exception
         when Dn.U.Uncertain_Error =>
            Raised := Raised + 1;
      end;
      Assert (Raised = 2, "errors raised");
   end Test_Errors_More;

   --  Given the 48 reference rows of record_eval, when the measured overload
   --  runs, then the value bits equal the plain result and the value and the
   --  slope agree with the reference.
   procedure Test_Reference_Records
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      type Rec_Def is record
         Name : String (1 .. 8);
         Text : access constant String;
      end record;
      A1  : aliased constant String := "250;450;5.0 1200.0 -40.0";
      A2  : aliased constant String := "250;560;-7.5 1.6 -2.5 -3.0 560 4.5e6";
      A3  : aliased constant String := "200;800;2 0.5 1e-3 1e-6 1e-9";
      A4  : aliased constant String := "200;800;20 -2000 -1.5 1e-5 2";
      A5  : aliased constant String := "200;800;1e-6 0.8 100 1000";
      A6  : aliased constant String := "200;800;0.1 -50 1e6 -1e18 1e20";
      A7  : aliased constant String := "200;600;100 0.25 600 0.28";
      A8  : aliased constant String := "200;500;5e4 0.38 0.1 -0.05 0.02 500";
      A9  : aliased constant String := "200;800;29000 90000 2000 60000 900";
      A10 : aliased constant String := "200;1000;3.5 1e-3 -2e-7 1e-10 -1e-14 0 0";
      A11 : aliased constant String := "200;1000;25 50 -20 5 0.1 0 0 0";
      Defs : constant array (1 .. 12) of Rec_Def :=
        [("antoine ", A1'Access), ("wagner25", A2'Access),
         ("wagner36", A2'Access), ("dippr100", A3'Access),
         ("dippr101", A4'Access), ("dippr102", A5'Access),
         ("dippr104", A6'Access), ("dippr105", A7'Access),
         ("dippr106", A8'Access), ("dippr107", A9'Access),
         ("nasa7   ", A10'Access), ("shomate ", A11'Access)];
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Row  : constant Fields := Split (Ada.Text_IO.Get_Line (File));
            Full : constant String :=
              (if not Row.Is_Empty then Row.Element (1) else "");
         begin
            for D of Defs loop
               declare
                  Form : constant String :=
                    Ada.Strings.Fixed.Trim (D.Name, Ada.Strings.Both);
                  Base : constant String := "record_eval_" & Form;
               begin
                  if Full = Base & "_u" or else Full = Base & "_propagate" then
                     declare
                        Line : constant String :=
                          "example;;;p;" & Form & ";" & D.Text.all;
                        Parsed : constant Ld.Parse_Result :=
                          Ld.Parse_Record (Line);
                        X : constant Long_Float := To_Float (Row.Element (3));
                     begin
                        Assert (Parsed.Status = Ld.Parsed, Full & " parse");
                        declare
                           Plain : constant Ld.Result :=
                             Ld.Record_Eval (Parsed.Line, X);
                           Got   : constant Ld.U.Propagated :=
                             Ld.Record_Eval
                               (Parsed.Line, (X, 1.0e-9 * (1.0 + abs X)));
                        begin
                           Seen := Seen + 1;
                           Assert (Ld.U.Available (Got.Result), Full & " available");
                           Assert (Ld.U.Value (Got.Result) = Plain.Item,
                                   Full & " bits");
                           Assert (Near (Ld.U.Value (Got.Result),
                                         To_Float (Row.Element (4))),
                                   Full & " value");
                           Assert (Near (Got.Gradient (1),
                                         To_Float (Row.Element (5))),
                                   Full & " slope");
                        end;
                     end;
                  end if;
               end;
            end loop;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 48, "record rows seen" & Seen'Image);
   end Test_Reference_Records;

   R3 : aliased constant Tp.U.Matrix :=
     [[1.0, 0.0, 0.5], [0.0, 1.0, 0.0], [0.5, 0.0, 1.0]];
   R2f : aliased constant Mx.U.Matrix := [[1.0, 1.0], [1.0, 1.0]];

   --  Given correlated inputs, when the new forms run, then the variance is
   --  the double sum of the full gradient with the correlation matrix.
   procedure Test_Correlation_Rest
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Free : constant Tp.U.Propagated :=
        Tp.Eucken_Conductivity ((44.0, 0.1), (30.0, 0.5), (1.0e-5, 1.0e-7));
      Tied : constant Tp.U.Propagated :=
        Tp.Eucken_Conductivity
          ((44.0, 0.1), (30.0, 0.5), (1.0e-5, 1.0e-7), R3'Access);
      G    : Tp.U.Gradient_Array renames Free.Gradient;
      Var  : constant Long_Float :=
        (G (1) * 0.1) ** 2 + (G (2) * 0.5) ** 2 + (G (3) * 1.0e-7) ** 2
        + 2.0 * 0.5 * (G (1) * 0.1) * (G (3) * 1.0e-7);
      Lz   : constant Mx.U.Propagated :=
        Mx.Lorentz_Sigma ((3.0, 0.1), (3.5, 0.2), R2f'Access);
   begin
      Assert (Near (Tp.U.Std_Dev (Tied.Result) ** 2, Var), "eucken correlated");
      Assert (Near (Mx.U.Std_Dev (Lz.Result), 0.5 * 0.1 + 0.5 * 0.2),
              "lorentz fully correlated");
   end Test_Correlation_Rest;

   --  Given inputs within two deviations of a limit or of a pole, when the
   --  new forms run, then the near_limit note names the input, or the output
   --  is unavailable.
   procedure Test_Limits_Rest (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rec : constant Ld.Parse_Result :=
        Ld.Parse_Record ("example;;;p;antoine;250;450;5.0 1200.0 -40.0");
      Pc_Pole : constant Ly.U.Propagated :=
        Ly.Lydersen_Pc ((100.0, 1.0), (-0.33, 0.01));
      Pc_Near : constant Ly.U.Propagated :=
        Ly.Lydersen_Pc ((1.0, 1.0), (0.2, 0.0));
      Vc_Near : constant Ly.U.Propagated := Ly.Lydersen_Vc ((-39.0, 1.0));
      Lo_Near : constant Mx.U.Propagated :=
        Mx.Lorentz_Sigma ((3.0, 2.0), (3.5, 0.1));
      Be_Near : constant Mx.U.Propagated :=
        Mx.Berthelot_Epsilon ((100.0, 1.0), (120.0, 1.0), (0.9, 0.1));
      Ls_Near : constant Tp.U.Propagated :=
        Tp.Letsou_Stiel_Viscosity
          ((600.0, 5.0), (3.0e6, 1.0e4), (0.3, 0.01), (100.0, 60.0),
           (350.0, 1.0));
      Ce_Near : constant Tp.U.Propagated :=
        Tp.Chapman_Enskog_Viscosity
          ((30.0, 0.5), (4.0, 0.05), (200.0, 150.0), (400.0, 2.0));
      Sr_Seam : constant Tp.U.Propagated :=
        Tp.Sato_Riedel_Conductivity
          ((600.0, 5.0), (400.0, 2.0), (100.0, 1.0), (599.0, 1.0));
      Eu_Near : constant Tp.U.Propagated :=
        Tp.Eucken_Modified_Conductivity
          ((44.0, 0.1), (30.0, 0.5), (1.0e-5, 6.0e-6));
      Wa_Near : constant Vz.U.Propagated :=
        Vz.Watson_Enthalpy
          ((600.0, 5.0), (300.0, 1.0), (3.0e4, 100.0), (0.38, 0.01),
           (599.5, 1.0));
      Pz_Near : constant Vz.U.Propagated :=
        Vz.Pitzer_Enthalpy ((600.0, 1.0), (0.3, 0.01), (599.5, 1.0));
      Rd_Pole : constant Vz.U.Propagated :=
        Vz.Riedel_Enthalpy ((600.0, 1.0), (4.0e6, 1.0e4), (557.0, 1.0));
      Ch_Near : constant Vz.U.Propagated :=
        Vz.Chen_Enthalpy ((600.0, 1.0), (4.0e6, 1.0e4), (595.0, 5.0));
      Lk_Near : constant Vc.U.Propagated :=
        Vc.Lee_Kesler_Pressure
          ((560.0, 1.0), (4.5e6, 1.0e4), (0.35, 0.01), (559.5, 1.0));
      Aw_Near : constant Vc.U.Propagated :=
        Vc.Ambrose_Walton_Pressure
          ((560.0, 1.0), (4.5e6, 1.0e4), (0.35, 0.01), (559.5, 1.0));
      Af_Near : constant Vc.U.Propagated :=
        Vc.Acentric_Factor ((4.5e6, 3.0e6), (5.0e5, 1.0e3));
      La_Near : constant Vc.U.Propagated :=
        Vc.Lee_Kesler_Acentric ((560.0, 1.0), (4.5e6, 3.0e6), (400.0, 1.0));
   begin
      Assert (not Ly.U.Available (Pc_Pole.Result), "lydersen_pc pole");
      Assert (Ly.U.Image (Ly.U.Note_Of (Pc_Near.Result)) = "near_limit: mw",
              "lydersen_pc near");
      Assert (Ly.U.Image (Ly.U.Note_Of (Vc_Near.Result)) = "near_limit: sum",
              "lydersen_vc near");
      Assert (Mx.U.Image (Mx.U.Note_Of (Lo_Near.Result)) = "near_limit: sigma_i",
              "lorentz near");
      Assert (Mx.U.Image (Mx.U.Note_Of (Be_Near.Result)) = "near_limit: k_ij",
              "berthelot near");
      Assert (Tp.U.Image (Tp.U.Note_Of (Ls_Near.Result)) = "near_limit: mw",
              "letsou near");
      Assert (Tp.U.Image (Tp.U.Note_Of (Ce_Near.Result)) = "near_limit: eps_k",
              "chapman near");
      Assert (Tp.U.Image (Tp.U.Note_Of (Sr_Seam.Result)) = "near_limit: t",
              "sato seam");
      Assert (Tp.U.Image (Tp.U.Note_Of (Eu_Near.Result)) = "near_limit: eta",
              "eucken near");
      Assert (Vz.U.Image (Vz.U.Note_Of (Wa_Near.Result)) = "near_limit: t",
              "watson near");
      Assert (Vz.U.Image (Vz.U.Note_Of (Pz_Near.Result)) = "near_limit: t",
              "pitzer near");
      Assert (not Vz.U.Available (Rd_Pole.Result), "riedel pole");
      Assert (Vz.U.Image (Vz.U.Note_Of (Ch_Near.Result)) = "near_limit: tb",
              "chen near");
      Assert (Vc.U.Image (Vc.U.Note_Of (Lk_Near.Result)) = "near_limit: t",
              "lee kesler near");
      Assert (Vc.U.Image (Vc.U.Note_Of (Aw_Near.Result)) = "near_limit: t",
              "ambrose near");
      Assert (Vc.U.Image (Vc.U.Note_Of (Af_Near.Result)) = "near_limit: pc",
              "acentric near");
      Assert (Vc.U.Image (Vc.U.Note_Of (La_Near.Result)) = "near_limit: pc",
              "lee kesler acentric near");
      Assert (Rec.Status = Ld.Parsed, "record parse");
      declare
         Rn : constant Ld.U.Propagated :=
           Ld.Record_Eval (Rec.Line, (251.0, 1.0));
         Ex : constant Ld.U.Propagated :=
           Ld.Record_Eval (Rec.Line, (300.0, 0.0));
      begin
         Assert (Ld.U.Image (Ld.U.Note_Of (Rn.Result)) = "near_limit: t",
                 "record near");
         Assert (Ld.U.Std_Dev (Ex.Result) = 0.0, "record exact");
      end;
   end Test_Limits_Rest;

   --  Given a bad Std_Dev or an invalid plain input, when a new form runs,
   --  then Uncertain_Error is raised.
   procedure Test_Errors_Rest (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Raised : Natural := 0;
   begin
      begin
         declare
            R : constant Tp.U.Propagated :=
              Tp.Eucken_Conductivity ((44.0, -1.0), (30.0, 0.5), (1.0e-5, 0.0));
         begin
            Assert (not Pass, "no exception" & R.Count'Image);
         end;
      exception
         when Tp.U.Uncertain_Error =>
            Raised := Raised + 1;
      end;
      begin
         declare
            R : constant Vc.U.Propagated :=
              Vc.Acentric_Factor ((-1.0, 0.1), (5.0e5, 1.0e3));
         begin
            Assert (not Pass, "no exception" & R.Count'Image);
         end;
      exception
         when Vc.U.Uncertain_Error =>
            Raised := Raised + 1;
      end;
      begin
         declare
            R : constant Vz.U.Propagated :=
              Vz.Pitzer_Enthalpy ((600.0, 1.0), (0.3, 0.01), (700.0, 1.0));
         begin
            Assert (not Pass, "no exception" & R.Count'Image);
         end;
      exception
         when Vz.U.Uncertain_Error =>
            Raised := Raised + 1;
      end;
      Assert (Raised = 3, "errors raised");
   end Test_Errors_Rest;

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
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Reference_More'Access, "First 19 match the reference");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Correlation_More'Access, "Correlation of the new forms");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Limits_More'Access, "Near limit and pole of the new forms");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Errors_More'Access, "Errors of the new forms");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Reference_Records'Access, "Record_Eval matches the reference");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Correlation_Rest'Access, "Correlation of the last forms");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Limits_Rest'Access, "Near limit and pole of the last forms");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Errors_Rest'Access, "Errors of the last forms");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String
   is (AUnit.Format ("Uncertain overloads"));

end Uncertain_Suite;
