--  Caller coefficients only. No property data is included.
--  SPARK_Mode is Off: correlations use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Dippr with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Coefficients is array (Positive range <>) of Real;
   subtype Coefficients_4 is Coefficients (1 .. 4);
   subtype Coefficients_5 is Coefficients (1 .. 5);
   --  Units: t and tc in K; results in caller coefficient units.
   --  Errors: Invalid_Input checks finite c before positive finite t.
   --  No_Value rejects nonfinite or nonzero subnormal results; signs are permitted.
   --  (((E*t+D)*t+C)*t+B)*t+A (Horner order).
   function Dippr_100 (C : Coefficients_5; T : Real) return Result;
   --  exp(((A+B/t)+C*ln(t))+D*t^E); also rejects negative results.
   function Dippr_101 (C : Coefficients_5; T : Real) return Result;
   --  A*t^B/((1+C/t)+D/(t*t)).
   function Dippr_102 (C : Coefficients_4; T : Real) return Result;
   --  (((A+B/t)+C/t^3)+D/t^8)+E/t^9.
   function Dippr_104 (C : Coefficients_5; T : Real) return Result;
   --  A/B^(1+((C-t)/C)^D). Check B,C>0 before t; then t<=C.
   function Dippr_105 (C : Coefficients_4; T : Real) return Result;
   --  A*w^((B+C*tr)+D*tr^2+E*tr^3), w=(tc-t)/tc, tr=t/tc.
   --  Check positive finite tc before t; then t<=tc.
   function Dippr_106 (C : Coefficients_5; Tc, T : Real) return Result;
   --  (A+B*(u/sinh(u))^2)+D*(v/cosh(v))^2; u=C/t, v=E/t.
   --  Check C,E>0 before t. An overflowing hyperbolic function gives ratio 0.
   function Dippr_107 (C : Coefficients_5; T : Real) return Result;
end Ricemath_Chem_Props.Dippr;
