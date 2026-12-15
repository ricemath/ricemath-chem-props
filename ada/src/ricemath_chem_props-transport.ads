--  SPARK_Mode is Off: correlations use float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Transport with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   --  Units: temperatures K, pc Pa, mw g/mol, sigma angstrom, cv J/(mol K),
   --  eta Pa s. Viscosity results Pa s, conductivity results W/(m K).
   --  Errors for all functions: Invalid_Input for the first invalid argument.
   --  All arguments positive finite except finite omega.
   --  No_Value for negative, nonfinite or nonzero subnormal results.
   --  eta=(e0+omega*e1)/xi; tr=t/tc, tr2=tr*tr.
   --  e0=((1.5174-2.135*tr)+0.75*tr2)*1e-5.
   --  e1=((4.2552-7.674*tr)+3.4*tr2)*1e-5.
   --  xi=2173.424*tc^(1/6)/sqrt(mw)/pc^(2/3).
   function Letsou_Stiel_Viscosity (Tc, Pc, Omega, Mw, T : Real) return Result;
   --  eta=2.669e-6*sqrt(mw*t)/(sigma^2*om), ts=t/eps_k.
   --  om=(1.16145*ts^(-0.14874)+0.52487*exp(-0.77320*ts))
   --  +2.16178*exp(-2.43787*ts).
   function Chapman_Enskog_Viscosity
     (Mw, Sigma, Eps_K, T : Real) return Result;
   --  k=(1.11/sqrt(mw))*(3+20*w^(2/3))/(3+20*wb^(2/3)).
   --  w=(tc-t)/tc, wb=(tc-tb)/tc. Check tb<tc before mw; t<=tc.
   function Sato_Riedel_Conductivity (Tc, Tb, Mw, T : Real) return Result;
   --  k=eta*(cv+2.25*R)/(mw*1e-3), R=8.31446261815324 J/(mol K).
   function Eucken_Conductivity (Mw, Cv, Eta : Real) return Result;
   --  k=eta*(1.32*cv+1.77*R)/(mw*1e-3).
   function Eucken_Modified_Conductivity (Mw, Cv, Eta : Real) return Result;
end Ricemath_Chem_Props.Transport;
