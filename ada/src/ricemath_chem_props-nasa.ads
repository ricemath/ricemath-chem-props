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
   --  T in K; NASA outputs dimensionless. a_i=A(i+1), u=T/1000.
   --  Invalid_Input: nonfinite a (NASA) or c (Shomate), then nonpositive/nonfinite T.
   --  No_Value for nonfinite or nonzero subnormal output. Signs are permitted.
   --  cp/R=sum(i=0..4, a_i*T^i), Horner order.
   function Nasa7_Cp_R (A : Coefficients_7; T : Real) return Result;
   --  h/(R*T)=sum(i=0..4, a_i*T^i/(i+1))+a5/T.
   function Nasa7_H_Rt (A : Coefficients_7; T : Real) return Result;
   --  s/R=a0*ln(T)+sum(i=1..4, a_i*T^i/i)+a6.
   function Nasa7_S_R (A : Coefficients_7; T : Real) return Result;
   --  cp/R=a0/T^2+a1/T+sum(i=2..6, a_i*T^(i-2)).
   function Nasa9_Cp_R (A : Coefficients_9; T : Real) return Result;
   --  h/(R*T)=-a0/T^2+a1*ln(T)/T+sum(i=2..6,a_i*T^(i-2)/(i-1))+a7/T.
   function Nasa9_H_Rt (A : Coefficients_9; T : Real) return Result;
   --  s/R=-a0/(2*T^2)-a1/T+a2*ln(T)+sum(i=3..6,a_i*T^(i-2)/(i-2))+a8.
   function Nasa9_S_R (A : Coefficients_9; T : Real) return Result;
   --  Shomate C=[A,B,C,D,E,F,G,H]; cp=A+B*u+C*u^2+D*u^3+E/u^2, J/(mol K).
   function Shomate_Cp (C : Coefficients_8; T : Real) return Result;
   --  H-H(298.15 K)=A*u+B*u^2/2+C*u^3/3+D*u^4/4-E/u+F-H, kJ/mol.
   function Shomate_Enthalpy (C : Coefficients_8; T : Real) return Result;
   --  Entropy=A*ln(u)+B*u+C*u^2/2+D*u^3/3-E/(2*u^2)+G in J/(mol K).
   function Shomate_Entropy (C : Coefficients_8; T : Real) return Result;
end Ricemath_Chem_Props.Nasa;
