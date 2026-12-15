--  Caller inputs only. No property data is included.
--  SPARK_Mode is Off: correlations use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Vapor_Cs with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   --  p=pc*exp(f0(tr)+omega*f1(tr)), tr=t/tc.
   --  f0=((5.92714-6.09648/tr)-1.28862*ln tr)+0.169347*tr^6.
   --  f1=((15.2518-15.6875/tr)-13.4721*ln tr)+0.43577*tr^6.
   --  K for tc,t. Pa for pc and the result.
   --  Invalid_Input: positive finite tc,pc, finite omega, positive finite t,
   --  then t<=tc (named t).
   --  No_Value: result less than 0, nonfinite or nonzero subnormal.
   function Lee_Kesler_Pressure (Tc, Pc, Omega, T : Real) return Result;
   --  p=pc*exp((g0+omega*g1)+omega^2*g2). Each g is
   --  (((q0*tau+q1*tau^1.5)+q2*tau^2.5)+q3*tau^5)/tr, tau=(tc-t)/tc.
   --  Same units and errors as Lee_Kesler_Pressure. The result is pc at t=tc.
   function Ambrose_Walton_Pressure (Tc, Pc, Omega, T : Real) return Result;
   --  omega=-log10(psat/pc)-1. psat is the pressure at t=0.7*tc, in pc units.
   --  Invalid_Input: positive finite pc, then positive finite psat.
   --  No_Value: the result is not a value of the type.
   function Acentric_Factor (Pc, Psat : Real) return Result;
   --  omega=(ln(101325/pc)-f0(th))/f1(th), th=tb/tc. K for tc,tb. Pa for pc.
   --  Invalid_Input: positive finite tc,pc,tb, then tb<tc (named tb).
   --  No_Value: the result is not a value of the type.
   function Lee_Kesler_Acentric (Tc, Pc, Tb : Real) return Result;
end Ricemath_Chem_Props.Vapor_Cs;
