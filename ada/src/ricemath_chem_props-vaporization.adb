with Ada.Numerics.Generic_Elementary_Functions;

--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Vaporization
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   package K is new Real_Constants (Real);
   Zero     : constant Long_Float := Long_Float'Value ("0.0");
   Infinity : constant Long_Float :=
     Long_Float'Last * Long_Float'Value ("2.0");
   --  The gas constant of the Rust crate, in J/(mol K).
   R        : constant Long_Float := K.Gas_Constant_64;

   function F64 (X : Real) return Long_Float
   is (Long_Float (X));

   --  Natural log with the C rules: log 0 is -inf, log of a negative is NaN.
   function Ln (X : Long_Float) return Long_Float is
   begin
      if X /= X or else X < 0.0 then
         return Zero / Zero;
      elsif X = 0.0 then
         return -Infinity;
      elsif X > Long_Float'Last then
         return X;
      end if;
      return Math.Log (X);
   end Ln;

   --  The first failed check, else the last one.
   function Or_Else (A, B : Numeric_Result) return Numeric_Result
   is (if A.Ok then B else A);

   --  A failed "must be less than tc" check, else an Ok value.
   function Below
     (Name, Reason : String; X, Limit : Long_Float) return Numeric_Result
   is (if X >= Limit
       then
         (False,
          Invalid_Input,
          Name'Length,
          Reason'Length,
          Invalid (Name, Reason))
       else (True, Invalid_Input, 0, 0, X));

   function Watson_Enthalpy
     (Tc, T_Ref, H_Ref, Exponent, T : Real) return Result
   is
      Check : constant Numeric_Result :=
        Or_Else
          (Or_Else
             (Or_Else
                (Or_Else
                   (Or_Else
                      (N.Check ("tc", F64 (Tc)),
                       N.Check ("t_ref", F64 (T_Ref))),
                    Below
                      ("t_ref",
                       "t_ref must be less than tc",
                       F64 (T_Ref),
                       F64 (Tc))),
                 N.Check ("h_ref", F64 (H_Ref))),
              N.Check ("n", F64 (Exponent))),
           N.Check ("t", F64 (T), True, F64 (Tc)));
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      return
        N.Finish
          (F64 (H_Ref)
           * N.Power
               ((F64 (Tc) - F64 (T)) / (F64 (Tc) - F64 (T_Ref)),
                F64 (Exponent)));
   end Watson_Enthalpy;

   function Pitzer_Enthalpy (Tc, Omega, T : Real) return Result is
      Check : constant Numeric_Result :=
        Or_Else
          (Or_Else
             (N.Check ("tc", F64 (Tc)), N.Check ("omega", F64 (Omega), False)),
           N.Check ("t", F64 (T), True, F64 (Tc)));
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         W : constant Long_Float := (F64 (Tc) - F64 (T)) / F64 (Tc);
         S : constant Long_Float :=
           7.08
           * N.Power (W, 0.354)
           + (10.95 * F64 (Omega)) * N.Power (W, 0.456);
      begin
         return N.Finish ((R * F64 (Tc)) * S);
      end;
   end Pitzer_Enthalpy;

   --  The checks of the two boiling-point methods.
   function Boiling_Checks (Tc, Pc, Tb : Real) return Numeric_Result
   is (Or_Else
         (Or_Else
            (Or_Else (N.Check ("tc", F64 (Tc)), N.Check ("pc", F64 (Pc))),
             N.Check ("tb", F64 (Tb))),
          Below ("tb", "tb must be less than tc", F64 (Tb), F64 (Tc))));

   function Riedel_Enthalpy (Tc, Pc, Tb : Real) return Result is
      Check : constant Numeric_Result := Boiling_Checks (Tc, Pc, Tb);
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         Tbr : constant Long_Float := F64 (Tb) / F64 (Tc);
         Kf  : constant Long_Float := ((1.093 * R) * F64 (Tc)) * Tbr;
      begin
         return
           N.Finish (Kf * ((Ln (F64 (Pc) / 1.0e5) - 1.013) / (0.930 - Tbr)));
      end;
   end Riedel_Enthalpy;

   function Chen_Enthalpy (Tc, Pc, Tb : Real) return Result is
      Check : constant Numeric_Result := Boiling_Checks (Tc, Pc, Tb);
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         Tbr : constant Long_Float := F64 (Tb) / F64 (Tc);
         Kf  : constant Long_Float := (R * F64 (Tc)) * Tbr;
         Num : constant Long_Float :=
           (3.978 * Tbr - 3.958) + 1.555 * Ln (F64 (Pc) / 1.0e5);
      begin
         return N.Finish (Kf * (Num / (1.07 - Tbr)));
      end;
   end Chen_Enthalpy;
end Ricemath_Chem_Props.Vaporization;
