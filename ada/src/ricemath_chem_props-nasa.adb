with Ada.Numerics.Generic_Elementary_Functions;
--  SPARK_Mode is Off: polynomials use float arithmetic.

package body Ricemath_Chem_Props.Nasa
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   --  Rust log(0) is negative infinity. Keep that intermediate value for Finish.
   Infinity : constant Long_Float :=
     Long_Float'Last * Long_Float'Value ("2.0");
   function Log (X : Long_Float) return Long_Float
   is (if X = 0.0 then -Infinity else Math.Log (X));
   type Wide_Array is array (0 .. 8) of Long_Float;
   function Formula
     (A : Wide_Array; T : Long_Float; Form : Positive) return Long_Float
   is
      S : constant Long_Float := T / 1000.0;
      function Left (B, C, D, E, F : Long_Float) return Long_Float
      is ((((B * T + C) * T + D) * T + E) * T + F);
      function Right (B, C, D, E, X : Long_Float) return Long_Float
      is (X * (B + X * (C + X * (D + X * E))));
      function Q (B, C, D, E : Long_Float) return Long_Float
      is (Right (A (3) / B, A (4) / C, A (5) / D, A (6) / E, T));
      B : constant Long_Float := A (0);
      C : constant Long_Float := A (1);
      D : constant Long_Float := A (2);
      E : constant Long_Float := A (3);
      F : constant Long_Float := A (4);
   begin
      case Form is
         when 1      =>
            return Left (F, E, D, C, B);

         when 2      =>
            return Left (F / 5.0, E / 4.0, D / 3.0, C / 2.0, B) + A (5) / T;

         when 3      =>
            return
              (B * Log (T) + Left (F / 4.0, E / 3.0, D / 2.0, C, 0.0)) + A (6);

         when 4      =>
            return ((B / T + C) / T + D) + Q (1.0, 1.0, 1.0, 1.0);

         when 5      =>
            return
              (((-B / T + C * Log (T)) / T + D) + Q (2.0, 3.0, 4.0, 5.0))
              + A (7) / T;

         when 6      =>
            return
              (((-B / (2.0 * T) - C) / T + D * Log (T))
               + Q (1.0, 2.0, 3.0, 4.0))
              + A (8);

         when 7      =>
            return (B + S * (C + S * (D + S * E))) + F / (S * S);

         when 8      =>
            return
              ((Right (B, C / 2.0, D / 3.0, E / 4.0, S) - F / S) + A (5))
              - A (7);

         when others =>
            return
              ((B * Log (S) + S * (C + S * (D / 2.0 + S * (E / 3.0))))
               - F / (2.0 * (S * S)))
              + A (6);
      end case;
   end Formula;
   function Evaluate
     (C : Coefficients; T : Real; Form : Positive) return Result
   is
      A : Wide_Array := [others => 0.0];
   begin
      for I in C'Range loop
         declare
            R : constant Numeric_Result :=
              N.Check
                ((if Form <= 6 then "a" else "c"), Long_Float (C (I)), False);
         begin
            if not R.Ok then
               return N.Fail (R.Err);
            end if;
            A (I - 1) := R.Item;
         end;
      end loop;
      declare
         R : constant Numeric_Result := N.Check ("t", Long_Float (T));
      begin
         if not R.Ok then
            return N.Fail (R.Err);
         end if;
      end;
      return N.Finish (Formula (A, Long_Float (T), Form), False);
   end Evaluate;
   function Nasa7_Cp_R (A : Coefficients_7; T : Real) return Result
   is (Evaluate (A, T, 1));
   function Nasa7_H_Rt (A : Coefficients_7; T : Real) return Result
   is (Evaluate (A, T, 2));
   function Nasa7_S_R (A : Coefficients_7; T : Real) return Result
   is (Evaluate (A, T, 3));
   function Nasa9_Cp_R (A : Coefficients_9; T : Real) return Result
   is (Evaluate (A, T, 4));
   function Nasa9_H_Rt (A : Coefficients_9; T : Real) return Result
   is (Evaluate (A, T, 5));
   function Nasa9_S_R (A : Coefficients_9; T : Real) return Result
   is (Evaluate (A, T, 6));
   function Shomate_Cp (C : Coefficients_8; T : Real) return Result
   is (Evaluate (C, T, 7));
   function Shomate_Enthalpy (C : Coefficients_8; T : Real) return Result
   is (Evaluate (C, T, 8));
   function Shomate_Entropy (C : Coefficients_8; T : Real) return Result
   is (Evaluate (C, T, 9));
end Ricemath_Chem_Props.Nasa;
