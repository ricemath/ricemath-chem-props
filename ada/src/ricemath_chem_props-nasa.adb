with Ada.Numerics.Generic_Elementary_Functions;
--  SPARK_Mode is Off: polynomials use float arithmetic.

package body Ricemath_Chem_Props.Nasa
  with SPARK_Mode => Off
is
   subtype F64 is Long_Float;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (F64);
   --  Rust log(0) is negative infinity. Keep that intermediate value for Finish.
   Infinity : constant F64 := F64'Last * F64'Value ("2.0");
   function Log (X : F64) return F64
   is (if X = 0.0 then -Infinity else Math.Log (X));
   type Wide_Array is array (0 .. 8) of F64;
   function Formula (A : Wide_Array; T : F64; Form : Positive) return F64 is
      S : constant F64 := T / 1000.0;
      function Left (V4, V3, V2, V1 : F64) return F64
      is (((V4 * T + V3) * T + V2) * T + V1);
      function Right (B, C, D, E, X : F64) return F64
      is (X * (B + X * (C + X * (D + X * E))));
      function Q (B, C, D, E : F64) return F64
      is (Right (A (3) / B, A (4) / C, A (5) / D, A (6) / E, T));
      B : constant F64 := A (0);
      C : constant F64 := A (1);
      D : constant F64 := A (2);
      E : constant F64 := A (3);
      F : constant F64 := A (4);
   begin
      return
        (case Form is
           when 1      => Left (F, E, D, C) * T + B,
           when 2      =>
             (Left (F / 5.0, E / 4.0, D / 3.0, C / 2.0) * T + B) + A (5) / T,
           when 3      =>
             (B * Log (T) + Left (F / 4.0, E / 3.0, D / 2.0, C) * T) + A (6),
           when 4      => ((B / T + C) / T + D) + Q (1.0, 1.0, 1.0, 1.0),
           when 5      =>
             (((-B / T + C * Log (T)) / T + D) + Q (2.0, 3.0, 4.0, 5.0))
             + A (7) / T,
           when 6      =>
             (((-B / (2.0 * T) - C) / T + D * Log (T))
              + Q (1.0, 2.0, 3.0, 4.0))
             + A (8),
           when 7      => (B + S * (C + S * (D + S * E))) + F / (S * S),
           when 8      =>
             ((Right (B, C / 2.0, D / 3.0, E / 4.0, S) - F / S) + A (5))
             - A (7),
           when others =>
             ((B * Log (S) + S * (C + S * (D / 2.0 + S * (E / 3.0))))
              - F / (2.0 * (S * S)))
             + A (6));
   end Formula;
   function Evaluate
     (C : Coefficients; T : Real; Form : Positive) return Result
   is
      A : Wide_Array := [others => 0.0];
   begin
      for I in C'Range loop
         A (I - 1) := F64 (C (I));
         if not (abs A (I - 1) <= F64'Last) then
            return
              N.Fail
                (Invalid ((if Form <= 6 then "a" else "c"), "must be finite"));
         end if;
      end loop;
      declare
         R : constant Numeric_Result := N.Check ("t", F64 (T));
      begin
         if not R.Ok then
            return N.Fail (R.Err);
         end if;
      end;
      return N.Finish (Formula (A, F64 (T), Form), False);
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
