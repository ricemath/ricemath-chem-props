with Ada.Numerics.Generic_Elementary_Functions;
with Interfaces;
with Ricemath_Chem_Props.Dippr;
with Ricemath_Chem_Props.Nasa;
with Ricemath_Chem_Props.Vapor;

package body Ricemath_Chem_Props.Loader
  with SPARK_Mode => Off
is
   package Vp is new Vapor (Long_Float);
   package Dp is new Dippr (Long_Float);
   package Ns is new Nasa (Long_Float);
   use type Interfaces.Unsigned_64;
   package Cmp renames Ricemath_Chem_Props.Compound;

   Zero : constant Long_Float := Long_Float'Value ("0.0");
   Inf  : constant Long_Float := Long_Float'Last * Long_Float'Value ("2.0");

   type Bounds is record
      First, Last : Integer;
   end record;
   type Field_List is array (1 .. 8) of Bounds;

   function Is_Space (C : Character) return Boolean
   is (C in ' ' | ASCII.HT | ASCII.LF | ASCII.CR | ASCII.VT | ASCII.FF);

   function Trim (S : String) return Bounds is
      B : Bounds := (S'First, S'Last);
   begin
      while B.First <= B.Last and then Is_Space (S (B.First)) loop
         B.First := B.First + 1;
      end loop;
      while B.Last >= B.First and then Is_Space (S (B.Last)) loop
         B.Last := B.Last - 1;
      end loop;
      return B;
   end Trim;

   function Lower (S : String) return String is
      R : String := S;
   begin
      for C of R loop
         if C in 'A' .. 'Z' then
            C := Character'Val (Character'Pos (C) + 32);
         end if;
      end loop;
      return R;
   end Lower;

   function Fail (Name, Reason : String) return Parse_Result
   is (Failed, 0, 0, Name'Length, Reason'Length, Invalid (Name, Reason));

   --  The grammar of the Rust f64 parse: a sign, digits with an optional
   --  point, an optional exponent; or inf, infinity, nan in any case.
   procedure Read_Number (S : String; Ok : out Boolean; X : out Long_Float) is
      Neg  : constant Boolean := S'Length > 0 and then S (S'First) = '-';
      I    : Integer :=
        (if S'Length > 0 and then S (S'First) in '+' | '-'
         then S'First + 1
         else S'First);
      Word : constant String := Lower (S (I .. S'Last));
      Int  : String (1 .. S'Length + 1) := [others => '0'];
      Frac : String (1 .. S'Length + 1) := [others => '0'];
      NI   : Natural := 0;
      NF   : Natural := 0;
      Expo : Natural := 0;
      Down : Boolean := False;
      Bad  : Boolean;
      procedure Digits_Of (Text : in out String; Count : in out Natural) is
      begin
         while I <= S'Last and then S (I) in '0' .. '9' loop
            Count := Count + 1;
            Text (Count) := S (I);
            I := I + 1;
         end loop;
      end Digits_Of;
      --  The sign and digits after the e; Bad when there is nothing after it.
      procedure Read_Exponent (Bad : out Boolean) is
      begin
         Bad := False;
         if I <= S'Last and then S (I) in '+' | '-' then
            Down := S (I) = '-';
            I := I + 1;
         end if;
         if I > S'Last then
            Bad := True;
            return;
         end if;
         while I <= S'Last and then S (I) in '0' .. '9' loop
            Expo :=
              Natural'Min (Expo * 10 + Character'Pos (S (I)) - 48, 99_999);
            I := I + 1;
         end loop;
      end Read_Exponent;
   begin
      Ok := False;
      X := 0.0;
      if Word = "nan" then
         X := Zero / Zero;
         Ok := True;
         return;
      elsif Word in "inf" | "infinity" then
         X := (if Neg then -Inf else Inf);
         Ok := True;
         return;
      end if;
      Digits_Of (Int, NI);
      if I <= S'Last and then S (I) = '.' then
         I := I + 1;
         Digits_Of (Frac, NF);
      end if;
      if NI + NF = 0 then
         return;
      end if;
      if I <= S'Last and then S (I) in 'e' | 'E' then
         I := I + 1;
         Read_Exponent (Bad);
         if Bad then
            return;
         end if;
      end if;
      if I <= S'Last then
         return;
      end if;
      declare
         Image : constant String := Natural'Image (Expo);
         Text  : constant String :=
           Int (1 .. Integer'Max (NI, 1))
           & "."
           & Frac (1 .. Integer'Max (NF, 1))
           & "e"
           & (if Down then "-" else "+")
           & Image (2 .. Image'Last);
      begin
         X := Long_Float'Value (Text);
      exception
         when Constraint_Error =>
            X := (if Down then 0.0 else Inf);
      end;
      X := (if Neg then -X else X);
      Ok := True;
   end Read_Number;

   procedure Read_Form
     (Name : String; Kind : out Form; Count : out Natural; Ok : out Boolean) is
   begin
      Ok := True;
      Kind := Antoine;
      Count := 3;
      if Name = "antoine" then
         null;
      elsif Name = "wagner25" or else Name = "wagner36" then
         Kind := (if Name = "wagner25" then Wagner25 else Wagner36);
         Count := 6;
      elsif Name in "dippr100" | "dippr101" | "dippr104" | "dippr107" then
         Kind := Form'Value (Name);
         Count := 5;
      elsif Name in "dippr102" | "dippr105" then
         Kind := Form'Value (Name);
         Count := 4;
      elsif Name = "dippr106" then
         Kind := Dippr106;
         Count := 6;
      elsif Name = "nasa7" then
         Kind := Nasa7;
         Count := 7;
      elsif Name = "shomate" then
         Kind := Shomate;
         Count := 8;
      else
         Ok := False;
      end if;
   end Read_Form;

   --  Reads the field as a whole number above 0. Ok False when it is not.
   procedure Read_Cid
     (S : String; Value : out Interfaces.Unsigned_64; Ok : out Boolean)
   is
      Limit : constant Interfaces.Unsigned_64 := Interfaces.Unsigned_64'Last;
   begin
      Value := 0;
      Ok := S'Length > 0;
      for K in
        (if S'Length > 1 and then S (S'First) = '+'
         then S'First + 1
         else S'First)
        .. S'Last
      loop
         declare
            D : constant Interfaces.Unsigned_64 :=
              Interfaces.Unsigned_64 (Character'Pos (S (K))) - 48;
         begin
            if S (K) not in '0' .. '9' or else Value > (Limit - D) / 10 then
               Ok := False;
               return;
            end if;
            Value := Value * 10 + D;
         end;
      end loop;
   end Read_Cid;

   --  Error text of the coefficient list, or "" when it is good.
   function Read_Coefficients
     (S : String; Count : Natural; Coef : out Coefficients) return String
   is
      P    : Integer := S'First;
      Used : Natural := 0;
      Ok   : Boolean;
   begin
      Coef := [others => 0.0];
      loop
         while P <= S'Last and then Is_Space (S (P)) loop
            P := P + 1;
         end loop;
         exit when P > S'Last;
         declare
            Start : constant Integer := P;
         begin
            while P <= S'Last and then not Is_Space (S (P)) loop
               P := P + 1;
            end loop;
            if Used = Count then
               return "too many coefficients";
            end if;
            Used := Used + 1;
            Read_Number (S (Start .. P - 1), Ok, Coef (Used));
            if not Ok then
               return "must be a number";
            elsif not (Coef (Used) >= -Long_Float'Last
                       and Coef (Used) <= Long_Float'Last)
            then
               return "must be finite";
            end if;
         end;
      end loop;
      return (if Used < Count then "too few coefficients" else "");
   end Read_Coefficients;

   --  Splits at ';' into 8 trimmed fields. False when the count is not 8.
   function Split (Line : String; Fields : out Field_List) return Boolean is
      Found : Natural := 0;
      Start : Integer := Line'First;
   begin
      Fields := [others => (1, 0)];
      for K in Line'First .. Line'Last + 1 loop
         if K > Line'Last or else Line (K) = ';' then
            Found := Found + 1;
            if Found > 8 then
               return False;
            end if;
            Fields (Found) := Trim (Line (Start .. K - 1));
            Start := K + 1;
         end if;
      end loop;
      return Found = 8;
   end Split;

   function Parse_Record (Text : String) return Parse_Result is
      Whole  : constant Bounds := Trim (Text);
      Fields : Field_List;
   begin
      if Whole.First > Whole.Last or else Text (Whole.First) = '#' then
         return (Blank, 0, 0, 0, 0);
      end if;
      declare
         Line : constant String := Text (Whole.First .. Whole.Last);
      begin
         if not Split (Line, Fields) then
            return Fail ("fields", "must have exactly eight fields");
         end if;
         declare
            function F (K : Positive) return String
            is (Line (Fields (K).First .. Fields (K).Last));
            Key        : constant String := F (2);
            Cid        : Cmp.Optional_Cid := Cmp.No_Cid;
            Checked    : Cmp.Result :=
              Cmp.New_Compound (F (1), Key, Key'Length > 0, Cmp.No_Cid);
            Kind       : Form;
            Count      : Natural;
            Ok         : Boolean;
            Tmin, Tmax : Long_Float;
            Coef       : Coefficients;
         begin
            if Cmp.Is_Ok (Checked) and then F (3)'Length > 0 then
               Cid.Present := True;
               Read_Cid (F (3), Cid.Value, Ok);
               if not Ok or else Cid.Value = 0 then
                  return Fail ("cid", "must be a positive whole number");
               end if;
               Checked := Cmp.New_Compound (F (1), Key, Key'Length > 0, Cid);
            end if;
            if not Cmp.Is_Ok (Checked) then
               return
                 Fail
                   (Cmp.Error_Of (Checked).Name,
                    Cmp.Error_Of (Checked).Reason);
            end if;
            Read_Form (F (5), Kind, Count, Ok);
            if not Ok then
               return Fail ("form", "unknown form");
            end if;
            Read_Number (F (6), Ok, Tmin);
            if not Ok then
               return Fail ("tmin", "must be a number");
            elsif not (Tmin > 0.0 and Tmin <= Long_Float'Last) then
               return Fail ("tmin", "must be finite and greater than 0");
            end if;
            Read_Number (F (7), Ok, Tmax);
            if not Ok then
               return Fail ("tmax", "must be a number");
            elsif not (Tmax >= -Long_Float'Last and Tmax <= Long_Float'Last)
            then
               return Fail ("tmax", "must be finite");
            elsif Tmax <= Tmin then
               return Fail ("tmax", "must be greater than tmin");
            end if;
            declare
               Bad : constant String := Read_Coefficients (F (8), Count, Coef);
            begin
               if Bad /= "" then
                  return Fail ("coefficients", Bad);
               end if;
            end;
            return
              (Parsed,
               F (1)'Length,
               F (4)'Length,
               0,
               0,
               (F (1)'Length,
                F (4)'Length,
                Cmp.Value (Checked),
                F (4),
                Kind,
                Tmin,
                Tmax,
                Coef,
                Count));
         end;
      end;
   end Parse_Record;

   function Record_Eval (Rec : Line_Record; T : Real) return Result is
      Time    : constant Long_Float := Long_Float (T);
      Checked : constant Numeric_Result := N.Check ("t", Time);
      C       : Coefficients renames Rec.Coefficient;
      W       : constant Vp.Coefficients_4 := [C (1), C (2), C (3), C (4)];
      D5      : constant Dp.Coefficients_5 := [for I in 1 .. 5 => C (I)];
      D4      : constant Dp.Coefficients_4 := [for I in 1 .. 4 => C (I)];
      A7      : constant Ns.Coefficients_7 := [for I in 1 .. 7 => C (I)];
      A8      : constant Ns.Coefficients_8 := [for I in 1 .. 8 => C (I)];
      function Done (R : Numeric_Result) return Result
      is (if R.Ok
          then N.Finish (R.Item, Positive => False)
          else N.Fail (R.Err));
      function Eval return Numeric_Result
      is (case Rec.Kind is
            when Antoine  =>
              Vp.N.Pack (Vp.Antoine_Pressure (C (1), C (2), C (3), Time)),
            when Wagner25 =>
              Vp.N.Pack (Vp.Wagner_Pressure (W, C (5), C (6), Time)),
            when Wagner36 =>
              Vp.N.Pack (Vp.Wagner36_Pressure (W, C (5), C (6), Time)),
            when Dippr100 => Dp.N.Pack (Dp.Dippr_100 (D5, Time)),
            when Dippr101 => Dp.N.Pack (Dp.Dippr_101 (D5, Time)),
            when Dippr102 => Dp.N.Pack (Dp.Dippr_102 (D4, Time)),
            when Dippr104 => Dp.N.Pack (Dp.Dippr_104 (D5, Time)),
            when Dippr105 => Dp.N.Pack (Dp.Dippr_105 (D4, Time)),
            when Dippr106 => Dp.N.Pack (Dp.Dippr_106 (D5, C (6), Time)),
            when Dippr107 => Dp.N.Pack (Dp.Dippr_107 (D5, Time)),
            when Nasa7    => Ns.N.Pack (Ns.Nasa7_Cp_R (A7, Time)),
            when Shomate  => Ns.N.Pack (Ns.Shomate_Cp (A8, Time)));
   begin
      if not Checked.Ok then
         return N.Fail (Checked.Err);
      elsif not (Time >= Rec.Tmin and then Time <= Rec.Tmax) then
         return
           N.Fail (Invalid ("t", "must be in the record temperature range"));
      end if;
      return Done (Eval);
   end Record_Eval;

   package Lm is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   --  The slope of the correlation of Rec in t, and the lower and upper
   --  limit of t for the near_limit note.
   procedure Record_Slope
     (Rec : Line_Record; T : Long_Float; Slope, Lo, Hi : out Long_Float)
   is
      C    : Coefficients renames Rec.Coefficient;
      A    : constant Long_Float := C (1);
      B    : constant Long_Float := C (2);
      Cc   : constant Long_Float := C (3);
      D    : constant Long_Float := C (4);
      E    : constant Long_Float := C (5);
      F    : constant Long_Float := C (6);
      Ln10 : constant Long_Float := 2.302_585_092_994_045_684;
      function Pw (X, Y : Long_Float) return Long_Float
      is (Lm."**" (X, Y));
   begin
      Lo := Rec.Tmin;
      Hi := Rec.Tmax;
      case Rec.Kind is
         when Antoine             =>
            declare
               Dd : constant Long_Float := T + Cc;
               P  : constant Long_Float := Lm.Exp ((A - B / Dd) * Ln10);
            begin
               Slope := P * Ln10 * B / (Dd * Dd);
               Lo := Long_Float'Max (Lo, -Cc);
            end;

         when Wagner25 | Wagner36 =>
            declare
               E3  : constant Long_Float :=
                 (if Rec.Kind = Wagner25 then 2.5 else 3.0);
               E4  : constant Long_Float :=
                 (if Rec.Kind = Wagner25 then 5.0 else 6.0);
               Tau : constant Long_Float := (E - T) / E;
               S   : constant Long_Float :=
                 ((A * Tau + B * Pw (Tau, 1.5)) + Cc * Pw (Tau, E3))
                 + D * Pw (Tau, E4);
               Ds  : constant Long_Float :=
                 ((A + 1.5 * B * Lm.Sqrt (Tau))
                  + (E3 * Cc) * Pw (Tau, E3 - 1.0))
                 + (E4 * D) * Pw (Tau, E4 - 1.0);
               P   : constant Long_Float := F * Lm.Exp ((E / T) * S);
            begin
               Slope := P * (-(E / (T * T)) * S - Ds / T);
               Hi := Long_Float'Min (Hi, E);
            end;

         when Dippr100 | Nasa7    =>
            Slope := ((4.0 * E * T + 3.0 * D) * T + 2.0 * Cc) * T + B;

         when Dippr101            =>
            declare
               Y : constant Long_Float :=
                 Lm.Exp (((A + B / T) + Cc * Lm.Log (T)) + D * Pw (T, E));
            begin
               Slope :=
                 Y * ((-B / (T * T) + Cc / T) + (D * E) * Pw (T, E - 1.0));
            end;

         when Dippr102            =>
            declare
               Q  : constant Long_Float := (1.0 + Cc / T) + D / (T * T);
               Dq : constant Long_Float :=
                 -Cc / (T * T) - (2.0 * D) / (T * T * T);
               Y  : constant Long_Float := (A * Pw (T, B)) / Q;
            begin
               Slope := Y * B / T - Y * Dq / Q;
            end;

         when Dippr104            =>
            declare
               T2 : constant Long_Float := T * T;
               T4 : constant Long_Float := T2 * T2;
               T9 : constant Long_Float := T4 * T4 * T;
            begin
               Slope :=
                 ((-B / T2 - (3.0 * Cc) / T4) - (8.0 * D) / T9)
                 - (9.0 * E) / (T9 * T);
            end;

         when Dippr105            =>
            declare
               W : constant Long_Float := (Cc - T) / Cc;
               Y : constant Long_Float := A / Pw (B, 1.0 + Pw (W, D));
            begin
               Slope := Y * Lm.Log (B) * D * Pw (W, D - 1.0) / Cc;
               Hi := Long_Float'Min (Hi, Cc);
            end;

         when Dippr106            =>
            declare
               W   : constant Long_Float := (F - T) / F;
               Tr  : constant Long_Float := T / F;
               Ex  : constant Long_Float :=
                 ((B + Cc * Tr) + D * (Tr * Tr)) + E * (Tr * Tr * Tr);
               Dex : constant Long_Float :=
                 ((Cc + 2.0 * D * Tr) + 3.0 * E * (Tr * Tr)) / F;
               Y   : constant Long_Float := A * Pw (W, Ex);
            begin
               Slope := Y * (Dex * Lm.Log (W) - Ex / (F * W));
               Hi := Long_Float'Min (Hi, F);
            end;

         when Dippr107            =>
            declare
               Us               : constant Long_Float := Cc / T;
               Vs               : constant Long_Float := E / T;
               Sh               : constant Long_Float := Lm.Sinh (Us);
               Ch               : constant Long_Float := Lm.Cosh (Vs);
               Ru, Dru, Rv, Drv : Long_Float;
            begin
               if abs Sh > Long_Float'Last then
                  Ru := 0.0;
                  Dru := 0.0;
               else
                  Ru := Us / Sh;
                  Dru := (Sh - Us * Lm.Cosh (Us)) / (Sh * Sh);
               end if;
               if abs Ch > Long_Float'Last then
                  Rv := 0.0;
                  Drv := 0.0;
               else
                  Rv := Vs / Ch;
                  Drv := (Ch - Vs * Lm.Sinh (Vs)) / (Ch * Ch);
               end if;
               Slope :=
                 B
                 * (2.0 * Ru * Dru)
                 * (-Cc / (T * T))
                 + D * (2.0 * Rv * Drv) * (-E / (T * T));
            end;

         when Shomate             =>
            declare
               S : constant Long_Float := T / 1000.0;
            begin
               Slope :=
                 (B + S * (2.0 * Cc + 3.0 * S * D) - (2.0 * E) / (S * S * S))
                 / 1000.0;
            end;
      end case;
   end Record_Slope;

   function Record_Eval
     (Rec : Line_Record; T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [1 => T];
   begin
      U.Check (V, R);
      declare
         P : constant Result := Record_Eval (Rec, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            Slope, Lo, Hi : Long_Float;
            Us            : constant Long_Float := Long_Float (T.Std_Dev);
            Xs            : constant Long_Float := Long_Float (T.Value);
         begin
            Record_Slope (Rec, Xs, Slope, Lo, Hi);
            return
              U.Build
                (P.Item,
                 [1 => Real (Slope)],
                 V,
                 R,
                 (if Us > 0.0
                    and then (Xs - 2.0 * Us < Long_Float'Max (Lo, 0.0)
                              or else Xs + 2.0 * Us > Hi)
                  then "t"
                  else ""));
         end;
      end;
   end Record_Eval;
end Ricemath_Chem_Props.Loader;
