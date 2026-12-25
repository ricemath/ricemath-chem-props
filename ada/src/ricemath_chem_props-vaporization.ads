--  SPARK_Mode is Off: correlations use float arithmetic.

with Ricemath_Chem_Props.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Vaporization with SPARK_Mode => Off is
   package N is new Numbers (Real);
   package U is new Ricemath_Chem_Props.Uncertain (Real);
   subtype Result is N.Result;
   --  h=h_ref*((tc-t)/(tc-t_ref))^exponent. K for tc,t_ref,t. The result is in
   --  the unit of h_ref. The exponent is the Rust argument n.
   --  Invalid_Input: positive finite tc, t_ref (then t_ref<tc), h_ref,
   --  exponent, t (then t<=tc, named t).
   --  No_Value: result less than 0 or not a value of the type.
   function Watson_Enthalpy
     (Tc, T_Ref, H_Ref, Exponent, T : Real) return Result;
   --  h=R*tc*(7.08*w^0.354+10.95*omega*w^0.456), w=(tc-t)/tc. K, J/mol.
   --  Invalid_Input: positive finite tc, finite omega, positive finite t,
   --  then t<=tc (named t).
   --  No_Value: result less than 0 or not a value of the type.
   function Pitzer_Enthalpy (Tc, Omega, T : Real) return Result;
   --  h=1.093*R*tc*tbr*(ln(pc/1e5)-1.013)/(0.930-tbr), tbr=tb/tc.
   --  K for tc,tb. Pa for pc. J/mol result.
   --  Invalid_Input: positive finite tc,pc,tb, then tb<tc (named tb).
   --  No_Value: result less than 0 or not a value of the type.
   function Riedel_Enthalpy (Tc, Pc, Tb : Real) return Result;
   --  h=R*tc*tbr*((3.978*tbr-3.958)+1.555*ln(pc/1e5))/(1.07-tbr).
   --  Same units and errors as Riedel_Enthalpy.
   function Chen_Enthalpy (Tc, Pc, Tb : Real) return Result;

   --  Measured-number forms, same names and argument order. The nominal value
   --  equals the plain result. Errors raise U.Uncertain_Error (the plain
   --  message; a bad Std_Dev names std_dev). Gradient in plain order. Note
   --  near_limit names an input within two deviations of its limit.
   function Watson_Enthalpy
     (Tc, T_Ref, H_Ref, Exponent, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Pitzer_Enthalpy
     (Tc, Omega, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Riedel_Enthalpy
     (Tc, Pc, Tb : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
   function Chen_Enthalpy
     (Tc, Pc, Tb : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated;
end Ricemath_Chem_Props.Vaporization;
