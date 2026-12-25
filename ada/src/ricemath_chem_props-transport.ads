--  SPARK_Mode is Off: correlations use float arithmetic.

with Ricemath_Chem_Props.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Transport with SPARK_Mode => Off is
   package N is new Numbers (Real);
   package U is new Ricemath_Chem_Props.Uncertain (Real);
   subtype Result is N.Result;
   --  Units: temperatures K, pc Pa, mw g/mol, sigma angstrom, cv J/(mol K),
   --  eta Pa s. Viscosity results Pa s, conductivity results W/(m K).
   --  All: Invalid_Input for first nonpositive/nonfinite argument; omega finite.
   --  No_Value for negative, nonfinite or nonzero subnormal output.
   --  eta=(e0+omega*e1)/xi; tr=t/tc, tr2=tr*tr; e0=((1.5174-2.135*tr)+0.75*tr2)*1e-5.
   --  e1=((4.2552-7.674*tr)+3.4*tr2)*1e-5.
   --  xi=2173.424*tc^(1/6)/sqrt(mw)/pc^(2/3).
   function Letsou_Stiel_Viscosity (Tc, Pc, Omega, Mw, T : Real) return Result;
   --  eta=2.669e-6*sqrt(mw*t)/(sigma^2*om), ts=t/eps_k.
   --  om=(1.16145*ts^(-0.14874)+0.52487*exp(-0.77320*ts))+2.16178*exp(-2.43787*ts).
   function Chapman_Enskog_Viscosity
     (Mw, Sigma, Eps_K, T : Real) return Result;
   --  k=(1.11/sqrt(mw))*(3+20*w^(2/3))/(3+20*wb^(2/3)).
   --  w=(tc-t)/tc, wb=(tc-tb)/tc. Check tb<tc before mw; t<=tc.
   function Sato_Riedel_Conductivity (Tc, Tb, Mw, T : Real) return Result;
   --  k=eta*(cv+2.25*R)/(mw*1e-3), R=8.31446261815324 J/(mol K).
   function Eucken_Conductivity (Mw, Cv, Eta : Real) return Result;
   --  k=eta*(1.32*cv+1.77*R)/(mw*1e-3).
   function Eucken_Modified_Conductivity (Mw, Cv, Eta : Real) return Result;

   --  Measured-number forms, same names and argument order. The nominal value
   --  equals the plain result. Errors raise U.Uncertain_Error (the plain
   --  message; a bad Std_Dev names std_dev). Gradient in plain order. Note
   --  near_limit names an input within two deviations of its limit.
   function Letsou_Stiel_Viscosity
     (Tc, Pc, Omega, Mw, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Chapman_Enskog_Viscosity
     (Mw, Sigma, Eps_K, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Sato_Riedel_Conductivity
     (Tc, Tb, Mw, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Eucken_Conductivity
     (Mw, Cv, Eta : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Eucken_Modified_Conductivity
     (Mw, Cv, Eta : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
end Ricemath_Chem_Props.Transport;
