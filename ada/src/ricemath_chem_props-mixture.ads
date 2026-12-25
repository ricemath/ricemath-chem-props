with Ricemath_Chem_Props.Uncertain;

--  Caller values only. No property data is included.
--  SPARK_Mode is Off: the rules use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Mixture with SPARK_Mode => Off is
   package U is new Ricemath_Chem_Props.Uncertain (Real);
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Vector is array (Positive range <>) of Real;
   --  sum(x(i)*tc(i)), tc in K.
   --  Invalid_Input: x non-empty and as long as tc, each x finite and at
   --  least 0, sum of x equal to 1 within 1e-9, then each tc finite and
   --  greater than 0. No_Value: nonfinite or nonzero subnormal result.
   function Kay_Tc (X, Tc : Vector) return Result;
   --  sum(x(i)*pc(i)), pc in the caller pressure unit; rules as for Kay_Tc.
   function Kay_Pc (X, Pc : Vector) return Result;
   --  sum(x(i)*omega(i)); rules as for Kay_Tc, but omega only needs to be
   --  finite.
   function Kay_Omega (X, Omega : Vector) return Result;
   --  (sigma_i+sigma_j)/2. Invalid_Input: sigma_i then sigma_j finite and
   --  greater than 0. No_Value: unrepresentable result.
   function Lorentz_Sigma (Sigma_I, Sigma_J : Real) return Result;
   --  (1-k_ij)*sqrt(eps_i*eps_j). Invalid_Input: eps_i, eps_j finite and at
   --  least 0, then k_ij finite and less than 1.
   function Berthelot_Epsilon (Eps_I, Eps_J, K_Ij : Real) return Result;

   --  Measured-number forms, same names and argument order. The nominal value
   --  equals the plain result. Errors raise U.Uncertain_Error (the plain
   --  message; a bad Std_Dev names std_dev). Gradient in plain order. Note
   --  near_limit names an input within two deviations of its limit.
   function Lorentz_Sigma
     (Sigma_I, Sigma_J : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Berthelot_Epsilon
     (Eps_I, Eps_J, K_Ij : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
end Ricemath_Chem_Props.Mixture;
