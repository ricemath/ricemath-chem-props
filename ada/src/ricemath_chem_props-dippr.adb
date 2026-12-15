with Ada.Numerics.Generic_Elementary_Functions;
--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Dippr
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   type Wide_Coefficients is array (1 .. 5) of Long_Float;
   function Formula
     (K : Wide_Coefficients; Tc, T : Long_Float; Form : Positive)
      return Long_Float
   is
      A                     : constant Long_Float := K (1);
      B                     : constant Long_Float := K (2);
      C                     : constant Long_Float := K (3);
      D                     : constant Long_Float := K (4);
      E                     : constant Long_Float := K (5);
      T3, T8, Tr, Tr2, R, S : Long_Float;
   begin
      case Form is
         when 100    =>
            return (((E * T + D) * T + C) * T + B) * T + A;

         when 101    =>
            return
              N.Exponential
                (((A + B / T) + C * Math.Log (T)) + D * N.Power (T, E));

         when 102    =>
            return (A * N.Power (T, B)) / ((1.0 + C / T) + D / (T * T));

         when 104    =>
            T3 := (T * T) * T;
            T8 := (T3 * T3) * (T * T);
            return (((A + B / T) + C / T3) + D / T8) + E / (T8 * T);

         when 105    =>
            return A / N.Power (B, 1.0 + N.Power ((C - T) / C, D));

         when 106    =>
            Tr := T / Tc;
            Tr2 := Tr * Tr;
            return
              A
              * N.Power
                  ((Tc - T) / Tc, ((B + C * Tr) + D * Tr2) + E * (Tr2 * Tr));

         when others =>
            R := N.Ratio (C / T, True);
            S := N.Ratio (E / T, False);
            return (A + B * (R * R)) + D * (S * S);
      end case;
   end Formula;
   function Evaluate
     (C : Coefficients; Tc, T : Real; Form : Positive) return Result
   is
      K     : Wide_Coefficients := [others => 0.0];
      Limit : Long_Float := Long_Float'Last;
   begin
      for I in C'Range loop
         declare
            R : constant Numeric_Result :=
              N.Check ("c", Long_Float (C (I)), False);
         begin
            if not R.Ok then
               return N.Fail (R.Err);
            end if;
            K (I) := R.Item;
         end;
      end loop;
      if Form = 105 and then (K (2) <= 0.0 or K (3) <= 0.0) then
         return N.Fail (Invalid ("c", "B and C must be greater than 0"));
      elsif Form = 107 and then (K (3) <= 0.0 or K (5) <= 0.0) then
         return N.Fail (Invalid ("c", "C and E must be greater than 0"));
      end if;
      if Form = 105 then
         Limit := K (3);
      elsif Form = 106 then
         declare
            R : constant Numeric_Result := N.Check ("tc", Long_Float (Tc));
         begin
            if not R.Ok then
               return N.Fail (R.Err);
            end if;
            Limit := R.Item;
         end;
      end if;
      declare
         R : constant Numeric_Result :=
           N.Check ("t", Long_Float (T), Limit => Limit);
      begin
         if not R.Ok then
            return N.Fail (R.Err);
         end if;
      end;
      return
        N.Finish
          (Formula (K, Long_Float (Tc), Long_Float (T), Form), Form = 101);
   end Evaluate;
   function Dippr_100 (C : Coefficients_5; T : Real) return Result
   is (Evaluate (C, 0.0, T, 100));
   function Dippr_101 (C : Coefficients_5; T : Real) return Result
   is (Evaluate (C, 0.0, T, 101));
   function Dippr_102 (C : Coefficients_4; T : Real) return Result
   is (Evaluate (C, 0.0, T, 102));
   function Dippr_104 (C : Coefficients_5; T : Real) return Result
   is (Evaluate (C, 0.0, T, 104));
   function Dippr_105 (C : Coefficients_4; T : Real) return Result
   is (Evaluate (C, 0.0, T, 105));
   function Dippr_106 (C : Coefficients_5; Tc, T : Real) return Result
   is (Evaluate (C, Tc, T, 106));
   function Dippr_107 (C : Coefficients_5; T : Real) return Result
   is (Evaluate (C, 0.0, T, 107));
end Ricemath_Chem_Props.Dippr;
