--  Caller coefficients only. No property data is included.
--  SPARK_Mode is Off: correlations use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Vapor with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Coefficients_4 is array (Positive range 1 .. 4) of Real;
   --  p=10^(a-b/(t+c)). Units follow the caller's base-10 coefficients.
   --  Invalid_Input: finite a,b,c,t in order, then t+c>0 (named t).
   --  No_Value: nonfinite or nonzero subnormal result. Zero is accepted.
   function Antoine_Pressure (A, B, C, T : Real) return Result;
   --  t=b/(a-log10(p))-c. Units follow the caller's coefficients.
   --  Invalid_Input: finite a,b,c, then positive finite p.
   --  No_Value: b/(a-log10(p)) is NaN or <=0, or result is unrepresentable.
   function Antoine_Temperature (A, B, C, P : Real) return Result;
   --  p=pc*exp((tc/t)*s), tau=(tc-t)/tc;
   --  s=((A*tau+B*tau^1.5)+C*tau^2.5)+D*tau^5. K; output in pc units.
   --  Invalid_Input: finite coef, positive finite tc,pc,t, then t<=tc.
   --  No_Value: nonfinite or nonzero subnormal result. Zero is accepted.
   function Wagner_Pressure
     (Coef : Coefficients_4; Tc, Pc, T : Real) return Result;
   --  Same equation, units and errors, with powers 3 and 6 replacing 2.5 and 5.
   function Wagner36_Pressure
     (Coef : Coefficients_4; Tc, Pc, T : Real) return Result;
end Ricemath_Chem_Props.Vapor;
