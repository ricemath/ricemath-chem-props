with Ada.Numerics.Generic_Elementary_Functions;

--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Vapor_Cs
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   Zero     : constant Long_Float := Long_Float'Value ("0.0");
   Infinity : constant Long_Float :=
     Long_Float'Last * Long_Float'Value ("2.0");
   --  1 atm in Pa.
   Atm      : constant Long_Float := 101_325.0;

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

   function F0 (Tr : Long_Float) return Long_Float is
      Ln_Tr : constant Long_Float := Ln (Tr);
      Tr6   : constant Long_Float := N.Power (Tr, 6.0);
   begin
      return ((5.92714 - 6.09648 / Tr) - 1.28862 * Ln_Tr) + 0.169_347 * Tr6;
   end F0;

   function F1 (Tr : Long_Float) return Long_Float is
      Ln_Tr : constant Long_Float := Ln (Tr);
      Tr6   : constant Long_Float := N.Power (Tr, 6.0);
   begin
      return ((15.2518 - 15.6875 / Tr) - 13.4721 * Ln_Tr) + 0.43577 * Tr6;
   end F1;

   --  The checks of the pressure functions, in the order of the signature.
   function Pressure_Checks (Tc, Pc, Omega, T : Real) return Numeric_Result
   is (Or_Else
         (Or_Else
            (Or_Else (N.Check ("tc", F64 (Tc)), N.Check ("pc", F64 (Pc))),
             N.Check ("omega", F64 (Omega), False)),
          N.Check ("t", F64 (T), True, F64 (Tc))));

   function Lee_Kesler_Pressure (Tc, Pc, Omega, T : Real) return Result is
      Check : constant Numeric_Result := Pressure_Checks (Tc, Pc, Omega, T);
      Tr    : constant Long_Float := F64 (T) / F64 (Tc);
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      return
        N.Finish
          (F64 (Pc)
           * N.Exponential (F0 (Tr) + F64 (Omega) * F1 (Tr)));
   end Lee_Kesler_Pressure;

   function Ambrose_Walton_Pressure (Tc, Pc, Omega, T : Real) return Result is
      Check : constant Numeric_Result := Pressure_Checks (Tc, Pc, Omega, T);
      Tr    : constant Long_Float := F64 (T) / F64 (Tc);
      Tau   : constant Long_Float := (F64 (Tc) - F64 (T)) / F64 (Tc);
      P15   : constant Long_Float := N.Power (Tau, 1.5);
      P25   : constant Long_Float := N.Power (Tau, 2.5);
      P5    : constant Long_Float := N.Power (Tau, 5.0);
      W     : constant Long_Float := F64 (Omega);
      function G (Q0, Q1, Q2, Q3 : Long_Float) return Long_Float
      is ((((Q0 * Tau + Q1 * P15) + Q2 * P25) + Q3 * P5) / Tr);
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         G0 : constant Long_Float := G (-5.97616, 1.29874, -0.60394, -1.06841);
         G1 : constant Long_Float := G (-5.03365, 1.11505, -5.41217, -7.46628);
         G2 : constant Long_Float := G (-0.64771, 2.41539, -4.26979, 3.25259);
      begin
         return
           N.Finish
             (F64 (Pc) * N.Exponential ((G0 + W * G1) + (W * W) * G2));
      end;
   end Ambrose_Walton_Pressure;

   function Acentric_Factor (Pc, Psat : Real) return Result is
      Check : constant Numeric_Result :=
        Or_Else (N.Check ("pc", F64 (Pc)), N.Check ("psat", F64 (Psat)));
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         Q : constant Long_Float := F64 (Psat) / F64 (Pc);
         L : constant Long_Float :=
           (if Q > 0.0 and then Q <= Long_Float'Last
            then Math.Log (Q, 10.0)
            else Ln (Q) / Ln (10.0));
      begin
         return N.Finish (-L - 1.0, False);
      end;
   end Acentric_Factor;

   function Lee_Kesler_Acentric (Tc, Pc, Tb : Real) return Result is
      Check : constant Numeric_Result :=
        Or_Else
          (Or_Else (N.Check ("tc", F64 (Tc)), N.Check ("pc", F64 (Pc))),
           N.Check ("tb", F64 (Tb)));
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      elsif F64 (Tb) >= F64 (Tc) then
         return N.Fail (Invalid ("tb", "must be less than tc"));
      end if;
      declare
         Th : constant Long_Float := F64 (Tb) / F64 (Tc);
      begin
         return
           N.Finish ((Ln (Atm / F64 (Pc)) - F0 (Th)) / F1 (Th), False);
      end;
   end Lee_Kesler_Acentric;
end Ricemath_Chem_Props.Vapor_Cs;
