--  Caller contribution sums only. No group table is included.
--  SPARK_Mode is Off: correlations use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Constantinou_Gani with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   --  Errors: Invalid_Input for sum; No_Value for negative or unrepresentable results.
   --  181.128 ln(sum), K. Requires finite positive sum.
   function Cg_Tc (Sum : Real) return Result;
   --  (1/(sum+0.10022)^2+1.3705)*1e5, Pa. Requires finite sum.
   function Cg_Pc (Sum : Real) return Result;
   --  (sum-0.00435)*1e-3, m^3/mol. Requires finite sum.
   function Cg_Vc (Sum : Real) return Result;
   --  204.359 ln(sum), K. Requires finite positive sum.
   function Cg_Tb (Sum : Real) return Result;
   --  102.425 ln(sum), K. Requires finite positive sum.
   function Cg_Tm (Sum : Real) return Result;
   --  0.4085*ln(sum+1.1507)^(1/0.5050), dimensionless. Finite positive sum.
   function Cg_Omega (Sum : Real) return Result;
end Ricemath_Chem_Props.Constantinou_Gani;
