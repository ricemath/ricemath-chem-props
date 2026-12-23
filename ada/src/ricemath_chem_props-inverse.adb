--  SPARK_Mode is Off: the solver uses float arithmetic.

with Ricemath_Chem_Props.Dippr;
with Ricemath_Chem_Props.Vapor;

package body Ricemath_Chem_Props.Inverse
  with SPARK_Mode => Off
is
   package Dp is new Ricemath_Chem_Props.Dippr (Long_Float);
   package Vp is new Ricemath_Chem_Props.Vapor (Long_Float);
   type Curve is
     (Wagner_25, Wagner_36, D100, D101, D102, D104, D105, D106, D107);
   type Longs is array (Positive range <>) of Long_Float;
   Grid  : constant := 64;
   Steps : constant := 200;

   function F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Eval
     (K : Curve; C : Longs; Tc, Pc, T : Long_Float) return Numeric_Result is
   begin
      case K is
         when Wagner_25 =>
            return
              Vp.N.Pack
                (Vp.Wagner_Pressure ([C (1), C (2), C (3), C (4)], Tc, Pc, T));

         when Wagner_36 =>
            return
              Vp.N.Pack
                (Vp.Wagner36_Pressure
                   ([C (1), C (2), C (3), C (4)], Tc, Pc, T));

         when D100      =>
            return Dp.N.Pack (Dp.Dippr_100 (Dp.Coefficients (C), T));

         when D101      =>
            return Dp.N.Pack (Dp.Dippr_101 (Dp.Coefficients (C), T));

         when D102      =>
            return Dp.N.Pack (Dp.Dippr_102 (Dp.Coefficients (C), T));

         when D104      =>
            return Dp.N.Pack (Dp.Dippr_104 (Dp.Coefficients (C), T));

         when D105      =>
            return Dp.N.Pack (Dp.Dippr_105 (Dp.Coefficients (C), T));

         when D106      =>
            return Dp.N.Pack (Dp.Dippr_106 (Dp.Coefficients (C), Tc, T));

         when D107      =>
            return Dp.N.Pack (Dp.Dippr_107 (Dp.Coefficients (C), T));
      end case;
   end Eval;

   --  The first failing check of the target and the range, else a zero value.
   function Range_Check (Y, Lo, Hi : Long_Float) return Numeric_Result is
   begin
      declare
         R : constant Numeric_Result := N.Check ("y", Y, False);
      begin
         if not R.Ok then
            return R;
         end if;
      end;
      declare
         R : constant Numeric_Result := N.Check ("t_lo", Lo);
      begin
         if not R.Ok then
            return R;
         end if;
      end;
      declare
         R : constant Numeric_Result := N.Check ("t_hi", Hi);
      begin
         if not R.Ok then
            return R;
         end if;
      end;
      if not (Lo < Hi) then
         return
           N.Pack (N.Fail (Invalid ("t_hi", "must be greater than t_lo")));
      end if;
      return (True, Invalid_Input, 0, 0, 0.0);
   end Range_Check;

   function Bisect
     (K : Curve; C : Longs; Tc, Pc, Y, Lo, Fa, Hi : Long_Float) return Result
   is
      A  : Long_Float := Lo;
      B  : Long_Float := Hi;
      Ga : constant Long_Float := Fa - Y;
   begin
      if Ga = 0.0 then
         return N.Finish (A, False);
      end if;
      for Unused in 1 .. Steps loop
         declare
            M : constant Long_Float := A + (B - A) / 2.0;
         begin
            exit when M <= A or else M >= B;
            declare
               Fm : constant Numeric_Result := Eval (K, C, Tc, Pc, M);
            begin
               if not Fm.Ok then
                  return N.Fail (Fm.Err);
               end if;
               if Fm.Item - Y = 0.0 then
                  return N.Finish (M, False);
               end if;
               if (Fm.Item - Y) * Ga > 0.0 then
                  A := M;
               else
                  B := M;
               end if;
            end;
         end;
      end loop;
      return N.Finish (A + (B - A) / 2.0, False);
   end Bisect;

   function Solve
     (K : Curve; C : Longs; Tc, Pc, Y, Lo, Hi : Long_Float) return Result
   is
      H        : constant Long_Float := (Hi - Lo) / Long_Float (Grid);
      First    : constant Numeric_Result := Eval (K, C, Tc, Pc, Lo);
      Prev_T   : Long_Float := Lo;
      Prev     : Long_Float;
      Dir      : Integer := 0;
      Found    : Boolean := False;
      A, Fa, B : Long_Float := 0.0;
   begin
      if not First.Ok then
         return N.Fail (First.Err);
      end if;
      Prev := First.Item;
      for Index in 1 .. Grid loop
         declare
            T   : constant Long_Float :=
              (if Index = Grid then Hi else Lo + H * Long_Float (Index));
            Cur : constant Numeric_Result := Eval (K, C, Tc, Pc, T);
            D   : Integer;
         begin
            if not Cur.Ok then
               return N.Fail (Cur.Err);
            end if;
            D :=
              (if Cur.Item > Prev then 1 elsif Cur.Item < Prev then -1 else 0);
            if D = 0 or else (Dir /= 0 and then D /= Dir) then
               return
                 N.Fail
                   (Absent
                      ("the function is not strictly monotone "
                       & "on the temperature range"));
            end if;
            Dir := D;
            if not Found and then (Prev - Y) * (Cur.Item - Y) <= 0.0 then
               Found := True;
               A := Prev_T;
               Fa := Prev;
               B := T;
            end if;
            Prev_T := T;
            Prev := Cur.Item;
         end;
      end loop;
      if not Found then
         return
           N.Fail
             (Absent
                ("the value is outside the range of the function "
                 & "on the temperature range"));
      end if;
      return Bisect (K, C, Tc, Pc, Y, A, Fa, B);
   end Solve;

   function Wagner
     (K                     : Curve;
      Coef                  : Coefficients_4;
      Tc, Pc, P, T_Lo, T_Hi : Real) return Result
   is
      Vals : constant Longs (1 .. 3) := [F64 (Tc), F64 (Pc), F64 (P)];
      C    : constant Longs (1 .. 4) :=
        [F64 (Coef (1)), F64 (Coef (2)), F64 (Coef (3)), F64 (Coef (4))];
   begin
      for X of C loop
         declare
            R : constant Numeric_Result := N.Check ("coef", X, False);
         begin
            if not R.Ok then
               return N.Fail (R.Err);
            end if;
         end;
      end loop;
      for I in Vals'Range loop
         declare
            R : constant Numeric_Result :=
              N.Check
                ((case I is
                    when 1      => "tc",
                    when 2      => "pc",
                    when others => "p"),
                 Vals (I));
         begin
            if not R.Ok then
               return N.Fail (R.Err);
            end if;
         end;
      end loop;
      declare
         R : constant Numeric_Result :=
           Range_Check (F64 (P), F64 (T_Lo), F64 (T_Hi));
      begin
         if not R.Ok then
            return N.Fail (R.Err);
         end if;
      end;
      if F64 (T_Hi) > F64 (Tc) then
         return
           N.Fail
             (Invalid ("t_hi", "must not exceed the critical temperature"));
      end if;
      return
        Solve (K, C, F64 (Tc), F64 (Pc), F64 (P), F64 (T_Lo), F64 (T_Hi));
   end Wagner;

   function Dippr
     (K : Curve; C : Coefficients; Tc, Y, T_Lo, T_Hi : Real) return Result
   is
      L : Longs (1 .. C'Length);
   begin
      for I in L'Range loop
         L (I) := F64 (C (C'First + I - 1));
         declare
            R : constant Numeric_Result := N.Check ("c", L (I), False);
         begin
            if not R.Ok then
               return N.Fail (R.Err);
            end if;
         end;
      end loop;
      if K = D106 then
         declare
            R : constant Numeric_Result := N.Check ("tc", F64 (Tc));
         begin
            if not R.Ok then
               return N.Fail (R.Err);
            end if;
         end;
      end if;
      declare
         R : constant Numeric_Result :=
           Range_Check (F64 (Y), F64 (T_Lo), F64 (T_Hi));
      begin
         if not R.Ok then
            return N.Fail (R.Err);
         end if;
      end;
      if K = D106 and then F64 (T_Hi) > F64 (Tc) then
         return
           N.Fail
             (Invalid ("t_hi", "must not exceed the critical temperature"));
      end if;
      return
        Solve (K, L, F64 (Tc), 0.0, F64 (Y), F64 (T_Lo), F64 (T_Hi));
   end Dippr;

   function Wagner_Temperature
     (Coef : Coefficients_4; Tc, Pc, P, T_Lo, T_Hi : Real) return Result
   is (Wagner (Wagner_25, Coef, Tc, Pc, P, T_Lo, T_Hi));
   function Wagner36_Temperature
     (Coef : Coefficients_4; Tc, Pc, P, T_Lo, T_Hi : Real) return Result
   is (Wagner (Wagner_36, Coef, Tc, Pc, P, T_Lo, T_Hi));
   function Dippr_100_Temperature
     (C : Coefficients_5; Y, T_Lo, T_Hi : Real) return Result
   is (Dippr (D100, C, 0.0, Y, T_Lo, T_Hi));
   function Dippr_101_Temperature
     (C : Coefficients_5; Y, T_Lo, T_Hi : Real) return Result
   is (Dippr (D101, C, 0.0, Y, T_Lo, T_Hi));
   function Dippr_102_Temperature
     (C : Coefficients_4; Y, T_Lo, T_Hi : Real) return Result
   is (Dippr (D102, C, 0.0, Y, T_Lo, T_Hi));
   function Dippr_104_Temperature
     (C : Coefficients_5; Y, T_Lo, T_Hi : Real) return Result
   is (Dippr (D104, C, 0.0, Y, T_Lo, T_Hi));
   function Dippr_105_Temperature
     (C : Coefficients_4; Y, T_Lo, T_Hi : Real) return Result
   is (Dippr (D105, C, 0.0, Y, T_Lo, T_Hi));
   function Dippr_106_Temperature
     (C : Coefficients_5; Tc, Y, T_Lo, T_Hi : Real) return Result
   is (Dippr (D106, C, Tc, Y, T_Lo, T_Hi));
   function Dippr_107_Temperature
     (C : Coefficients_5; Y, T_Lo, T_Hi : Real) return Result
   is (Dippr (D107, C, 0.0, Y, T_Lo, T_Hi));
end Ricemath_Chem_Props.Inverse;
