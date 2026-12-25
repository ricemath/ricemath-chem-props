--  SPARK_Mode is Off: correlations use float arithmetic.

with Ricemath_Chem_Props.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Joback with SPARK_Mode => Off is
   package N is new Numbers (Real);
   package U is new Ricemath_Chem_Props.Uncertain (Real);
   subtype Result is N.Result;
   type Heat_Sums is array (Positive range 1 .. 4) of Real;
   type Viscosity_Sums is array (Positive range 1 .. 2) of Real;
   --  Invalid_Input: nonfinite inputs in signature order; tb, atoms, mw, t must be positive.
   --  No_Value rejects nonfinite/subnormal results and negative values, except Hf, Gf, Hfus, Cp.
   --  198+sum, boiling temperature in K.
   function Joback_Tb (Sum : Real) return Result;
   --  122.5+sum, melting temperature in K.
   function Joback_Tm (Sum : Real) return Result;
   --  tb/((0.584+0.965*sum)-sum*sum), critical temperature in K; tb in K.
   function Joback_Tc (Tb, Sum : Real) return Result;
   --  1e5/d^2, d=(0.113+0.0032*atoms)-sum, Pa; atoms is unitless.
   function Joback_Pc (Atoms, Sum : Real) return Result;
   --  (17.5+sum)*1e-6, critical molar volume in m^3/mol.
   function Joback_Vc (Sum : Real) return Result;
   --  (68.29+sum)*1e3, formation enthalpy in J/mol.
   function Joback_Hf (Sum : Real) return Result;
   --  (53.88+sum)*1e3, formation Gibbs energy in J/mol.
   function Joback_Gf (Sum : Real) return Result;
   --  (15.30+sum)*1e3, vaporization enthalpy in J/mol.
   function Joback_Hvap (Sum : Real) return Result;
   --  (-0.88+sum)*1e3, fusion enthalpy in J/mol.
   function Joback_Hfus (Sum : Real) return Result;
   --  a0+t*(a1+t*(a2+t*a3)), J/(mol K); t in K.
   --  a=[s0-37.93,s1+0.210,s2-3.91e-4,s3+2.06e-7].
   function Joback_Cp (Sums : Heat_Sums; T : Real) return Result;
   --  mw*exp(((s0-597.82)/t+s1)-11.202), Pa s; mw in g/mol, t in K.
   function Joback_Viscosity
     (Mw : Real; Sums : Viscosity_Sums; T : Real) return Result;

   --  Measured-number forms, same names and argument order. The nominal value
   --  equals the plain result. Errors raise U.Uncertain_Error (the plain message;
   --  a bad Std_Dev names std_dev). Gradient in plain order. Note near_limit names
   --  an input within two deviations of its limit; unavailable at a pole.
   function Joback_Tc
     (Tb, Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Joback_Pc
     (Atoms, Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Joback_Tb
     (Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Joback_Tm
     (Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Joback_Vc
     (Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Joback_Hf
     (Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Joback_Gf
     (Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Joback_Hvap
     (Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Joback_Hfus
     (Sum : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
end Ricemath_Chem_Props.Joback;
