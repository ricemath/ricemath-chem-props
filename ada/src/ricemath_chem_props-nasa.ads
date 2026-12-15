--  SPARK_Mode is Off: polynomials use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Nasa with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Coefficients is array (Positive range <>) of Real;
   subtype Coefficients_7 is Coefficients (1 .. 7);
   subtype Coefficients_9 is Coefficients (1 .. 9);
   subtype Coefficients_8 is Coefficients (1 .. 8);
   --  t is K. NASA results are dimensionless; a0 is A(1), etc.
   --  All functions check finite coefficients before positive finite t.
   --  Invalid_Input names a (NASA) or c (Shomate), then t.
   --  No_Value rejects nonfinite or nonzero subnormal results; signs are permitted.
   --  cp/R = a0+a1*t+a2*t^2+a3*t^3+a4*t^4, evaluated in Horner order.
   function Nasa7_Cp_R (A : Coefficients_7; T : Real) return Result;
   --  h/(R*t) = a0+a1*t/2+a2*t^2/3+a3*t^3/4+a4*t^4/5+a5/t.
   function Nasa7_H_Rt (A : Coefficients_7; T : Real) return Result;
   --  s/R = a0*ln(t)+a1*t+a2*t^2/2+a3*t^3/3+a4*t^4/4+a6.
   function Nasa7_S_R (A : Coefficients_7; T : Real) return Result;
   --  cp/R = a0/t^2+a1/t+a2+a3*t+a4*t^2+a5*t^3+a6*t^4.
   function Nasa9_Cp_R (A : Coefficients_9; T : Real) return Result;
   --  h/(R*t) = -a0/t^2+a1*ln(t)/t+a2+a3*t/2+a4*t^2/3
   --  +a5*t^3/4+a6*t^4/5+a7/t.
   function Nasa9_H_Rt (A : Coefficients_9; T : Real) return Result;
   --  s/R = -a0/(2*t^2)-a1/t+a2*ln(t)+a3*t+a4*t^2/2
   --  +a5*t^3/3+a6*t^4/4+a8.
   function Nasa9_S_R (A : Coefficients_9; T : Real) return Result;
   --  Shomate c=[A,B,C,D,E,F,G,H], u=t/1000.
   --  cp=A+B*u+C*u^2+D*u^3+E/u^2 in J/(mol K).
   function Shomate_Cp (C : Coefficients_8; T : Real) return Result;
   --  Enthalpy relative to 298.15 K in kJ/mol:
   --  A*u+B*u^2/2+C*u^3/3+D*u^4/4-E/u+F-H.
   function Shomate_Enthalpy (C : Coefficients_8; T : Real) return Result;
   --  Entropy=A*ln(u)+B*u+C*u^2/2+D*u^3/3-E/(2*u^2)+G in J/(mol K).
   function Shomate_Entropy (C : Coefficients_8; T : Real) return Result;
end Ricemath_Chem_Props.Nasa;
