--  Lydersen estimates from caller sums. No parameter table is included.
--  SPARK_Mode is Off: correlations use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Lydersen with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   --  Errors: Invalid_Input in signature order for nonpositive/nonfinite
   --  tb or mw, then nonfinite sum. No_Value for negative, nonfinite or
   --  nonzero subnormal results in Real.
   --  tb/((0.567+sum)-sum*sum), critical temperature in K; tb in K.
   function Lydersen_Tc (Tb, Sum : Real) return Result;
   --  (101325*mw)/(0.34+sum)^2, critical pressure in Pa; mw in g/mol.
   function Lydersen_Pc (Mw, Sum : Real) return Result;
   --  (40+sum)*1e-6, critical molar volume in m^3/mol; finite sum.
   function Lydersen_Vc (Sum : Real) return Result;
end Ricemath_Chem_Props.Lydersen;
