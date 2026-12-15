--  SPARK_Mode is Off: correlations use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Joback with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Heat_Sums is array (Positive range 1 .. 4) of Real;
   type Viscosity_Sums is array (Positive range 1 .. 2) of Real;
   --  Invalid_Input: nonfinite sums or nonpositive tb, atoms, mw, t, in argument order.
   --  No_Value: nonfinite/subnormal results; negative except Hf, Gf, Hfus, Cp.
   --  198+sum, boiling temperature in K.
   --  Invalid_Input: nonfinite sum. No_Value: negative or unrepresentable result.
   function Joback_Tb (Sum : Real) return Result;
   --  122.5+sum, melting temperature in K.
   --  Invalid_Input: nonfinite sum. No_Value: negative or unrepresentable result.
   function Joback_Tm (Sum : Real) return Result;
   --  tb/((0.584+0.965*sum)-sum*sum), critical temperature in K; tb in K.
   --  Invalid_Input: nonpositive/nonfinite tb, then nonfinite sum.
   --  No_Value: negative or unrepresentable result.
   function Joback_Tc (Tb, Sum : Real) return Result;
   --  1e5/d^2, d=(0.113+0.0032*atoms)-sum, Pa; atoms is unitless.
   --  Invalid_Input: nonpositive/nonfinite atoms, then nonfinite sum.
   --  No_Value: unrepresentable result.
   function Joback_Pc (Atoms, Sum : Real) return Result;
   --  (17.5+sum)*1e-6, critical molar volume in m^3/mol.
   --  Invalid_Input: nonfinite sum. No_Value: negative or unrepresentable result.
   function Joback_Vc (Sum : Real) return Result;
   --  (68.29+sum)*1e3, formation enthalpy in J/mol.
   --  Invalid_Input: nonfinite sum. No_Value: unrepresentable result.
   function Joback_Hf (Sum : Real) return Result;
   --  (53.88+sum)*1e3, formation Gibbs energy in J/mol.
   --  Invalid_Input: nonfinite sum. No_Value: unrepresentable result.
   function Joback_Gf (Sum : Real) return Result;
   --  (15.30+sum)*1e3, vaporization enthalpy in J/mol.
   --  Invalid_Input: nonfinite sum. No_Value: negative or unrepresentable result.
   function Joback_Hvap (Sum : Real) return Result;
   --  (-0.88+sum)*1e3, fusion enthalpy in J/mol.
   --  Invalid_Input: nonfinite sum. No_Value: unrepresentable result.
   function Joback_Hfus (Sum : Real) return Result;
   --  a0+t*(a1+t*(a2+t*a3)), J/(mol K); t in K.
   --  a=[s0-37.93,s1+0.210,s2-3.91e-4,s3+2.06e-7].
   --  Invalid_Input: nonfinite sums, then nonpositive/nonfinite t.
   --  No_Value: unrepresentable result; negative values are accepted.
   function Joback_Cp (Sums : Heat_Sums; T : Real) return Result;
   --  mw*exp(((s0-597.82)/t+s1)-11.202), Pa s; mw in g/mol, t in K.
   --  Invalid_Input: nonpositive/nonfinite mw, nonfinite sums, then invalid t.
   --  t must be finite and positive. No_Value: negative or unrepresentable result.
   function Joback_Viscosity
     (Mw : Real; Sums : Viscosity_Sums; T : Real) return Result;
end Ricemath_Chem_Props.Joback;
