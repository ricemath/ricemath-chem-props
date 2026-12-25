--  SPARK_Mode is Off: correlations use float arithmetic.

with Ricemath_Chem_Props.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Lydersen with SPARK_Mode => Off is
   package N is new Numbers (Real);
   package U is new Ricemath_Chem_Props.Uncertain (Real);
   subtype Result is N.Result;
   --  Invalid_Input: nonfinite inputs in signature order; tb and mw must be positive.
   --  No_Value: negative, nonfinite or nonzero subnormal results in Real.
   --  tb/((0.567+sum)-sum*sum), critical temperature in K; tb in K.
   function Lydersen_Tc (Tb, Sum : Real) return Result;
   --  (101325*mw)/(0.34+sum)^2, critical pressure in Pa; mw in g/mol.
   function Lydersen_Pc (Mw, Sum : Real) return Result;
   --  (40+sum)*1e-6, critical molar volume in m^3/mol; finite sum.
   function Lydersen_Vc (Sum : Real) return Result;

   --  Measured-number forms, same names and argument order. The nominal value
   --  equals the plain result. Errors raise U.Uncertain_Error (the plain message;
   --  a bad Std_Dev names std_dev). Gradient in plain order. Note near_limit names
   --  an input within two deviations of its limit; unavailable at a pole.
   function Lydersen_Tc
     (Tb, Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated;
   function Lydersen_Pc
     (Mw, Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated;
   function Lydersen_Vc
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated;
end Ricemath_Chem_Props.Lydersen;
