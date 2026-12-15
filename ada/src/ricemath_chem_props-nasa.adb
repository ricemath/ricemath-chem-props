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
      Q : Long_Float;
      function Tail (D0, D1, D2, D3 : Long_Float) return Long_Float
      is (T
          * (A (3)
             / D0
             + T * (A (4) / D1 + T * (A (5) / D2 + T * (A (6) / D3)))));
      function Divisor (I : Positive) return Long_Float
      is (if Form = 1
          then 1.0
          elsif Form = 2
          then Long_Float (I + 1)
          else Long_Float (I));
   begin
      case Form is
         when 1 .. 3 =>
            Q := A (4) / Divisor (4);
            for I in reverse 1 .. 3 loop
               Q := Q * T + A (I) / Divisor (I);
            end loop;
            if Form = 1 then
               return Q * T + A (0);
            elsif Form = 2 then
               return (Q * T + A (0)) + A (5) / T;
            else
               return (A (0) * Log (T) + Q * T) + A (6);
            end if;

         when 4      =>
            return
              ((A (0) / T + A (1)) / T + A (2)) + Tail (1.0, 1.0, 1.0, 1.0);

         when 5      =>
            return
              (((-A (0) / T + A (1) * Log (T)) / T + A (2))
               + Tail (2.0, 3.0, 4.0, 5.0))
              + A (7) / T;

         when 6      =>
            return
              (((-A (0) / (2.0 * T) - A (1)) / T + A (2) * Log (T))
               + Tail (1.0, 2.0, 3.0, 4.0))
              + A (8);

         when 7      =>
            return
              (A (0) + S * (A (1) + S * (A (2) + S * A (3))))
              + A (4) / (S * S);

         when 8      =>
            return
              ((S
                * (A (0)
                   + S * (A (1) / 2.0 + S * (A (2) / 3.0 + S * (A (3) / 4.0))))
                - A (4) / S)
               + A (5))
              - A (7);

         when others =>
            return
              ((A (0)
                * Log (S)
                + S * (A (1) + S * (A (2) / 2.0 + S * (A (3) / 3.0))))
               - A (4) / (2.0 * (S * S)))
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
