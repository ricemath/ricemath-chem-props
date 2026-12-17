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
      procedure Digits_Of (Text : in out String; Count : in out Natural) is
      begin
         while I <= S'Last and then S (I) in '0' .. '9' loop
            Count := Count + 1;
            Text (Count) := S (I);
            I := I + 1;
         end loop;
      end Digits_Of;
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
         if I <= S'Last and then S (I) in '+' | '-' then
            Down := S (I) = '-';
            I := I + 1;
         end if;
         if I > S'Last then
            return;
         end if;
         while I <= S'Last and then S (I) in '0' .. '9' loop
            Expo :=
              Natural'Min (Expo * 10 + Character'Pos (S (I)) - 48, 99_999);
            I := I + 1;
         end loop;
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
      elsif Time < Rec.Tmin or else Time > Rec.Tmax then
         return
           N.Fail (Invalid ("t", "must be in the record temperature range"));
      end if;
      return Done (Eval);
   end Record_Eval;
end Ricemath_Chem_Props.Loader;
