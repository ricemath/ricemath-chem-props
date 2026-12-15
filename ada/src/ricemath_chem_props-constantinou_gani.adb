with Ada.Numerics.Generic_Elementary_Functions;
--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Constantinou_Gani
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   function Estimate
     (Sum : Real; Form : Positive; Factor : Long_Float := 0.0) return Result
   is
      S : constant Long_Float := Long_Float (Sum);
      C : constant Numeric_Result :=
        N.Check ("sum", S, Form /= 2 and Form /= 3);
      D : Long_Float;
   begin
      if not C.Ok then
         return N.Fail (C.Err);
      end if;
      case Form is
         when 1      =>
            return N.Finish (Factor * Math.Log (S));

         when 2      =>
            D := S + 0.10022;
            return N.Finish ((1.0 / (D * D) + 1.3705) * 1.0e5);

         when 3      =>
            return N.Finish ((S - 0.00435) * 1.0e-3);

         when others =>
            return
              N.Finish
                (0.4085 * N.Power (Math.Log (S + 1.1507), 1.0 / 0.5050));
      end case;
   end Estimate;
   function Cg_Tc (Sum : Real) return Result
   is (Estimate (Sum, 1, 181.128));
   function Cg_Pc (Sum : Real) return Result
   is (Estimate (Sum, 2));
   function Cg_Vc (Sum : Real) return Result
   is (Estimate (Sum, 3));
   function Cg_Tb (Sum : Real) return Result
   is (Estimate (Sum, 1, 204.359));
   function Cg_Tm (Sum : Real) return Result
   is (Estimate (Sum, 1, 102.425));
   function Cg_Omega (Sum : Real) return Result
   is (Estimate (Sum, 4));
end Ricemath_Chem_Props.Constantinou_Gani;
