--  SPARK_Mode is Off: correlations use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Density with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   --  Units: temperatures K, pressure Pa, volumes m^3/mol; zra and omega dimensionless.
   --  Errors: Invalid_Input for the first invalid argument in signature order;
   --  No_Value for negative, nonfinite or nonzero subnormal results.
   --  R*tc/pc*zra^(1+((tc-t)/tc)^(2/7)). All positive finite, t<=tc.
   function Rackett_Volume (Tc, Pc, Zra, T : Real) return Result;
   --  v_ref*zra^(w^(2/7)-wr^(2/7)), w=(tc-t)/tc, wr=(tc-t_ref)/tc.
   --  All positive finite; t_ref<=tc checked before v_ref; t<=tc.
   function Rackett_Volume_Ref (Tc, Zra, T_Ref, V_Ref, T : Real) return Result;
   --  v_star*v0*(1-omega*vd). w=(tc-t)/tc, q=w^(1/3), tr=t/tc.
   --  v0=1-1.52816*q+1.43907*q^2-0.81446*w+0.190454*q*w.
   --  vd=(-0.296123+0.386914*tr-0.0427258*tr^2-0.0480645*tr^3)/(tr-1.00001).
   --  All positive finite except finite omega; t<=tc; 0.25<=tr<=0.95.
   function Costald_Volume (Tc, V_Star, Omega, T : Real) return Result;
end Ricemath_Chem_Props.Density;
