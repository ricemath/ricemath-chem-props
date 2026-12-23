--  Caller coefficients only. No property data is included.
--  SPARK_Mode is Off: the solver uses float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Inverse with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Coefficients is array (Positive range <>) of Real;
   subtype Coefficients_4 is Coefficients (1 .. 4);
   subtype Coefficients_5 is Coefficients (1 .. 5);
   --  Finds t in [t_lo,t_hi] K with the forward function of the form equal to
   --  the target. A 64-interval grid finds the bracket; bisection finishes.
   --  Invalid_Input: finite coefficients, the target, positive finite t_lo
   --  and t_hi, t_lo<t_hi (named t_hi); the critical forms also need t_hi<=tc.
   --  No_Value: a form that is not strictly monotone on the range (grid), a
   --  target outside the end values, or an unrepresentable result.
   --  Wagner 2.5-5; p in pc units. Positive finite tc, pc and p.
   function Wagner_Temperature
     (Coef : Coefficients_4; Tc, Pc, P, T_Lo, T_Hi : Real) return Result;
   --  Wagner 3-6; rules and errors as for Wagner_Temperature.
   function Wagner36_Temperature
     (Coef : Coefficients_4; Tc, Pc, P, T_Lo, T_Hi : Real) return Result;
   function Dippr_100_Temperature
     (C : Coefficients_5; Y, T_Lo, T_Hi : Real) return Result;
   function Dippr_101_Temperature
     (C : Coefficients_5; Y, T_Lo, T_Hi : Real) return Result;
   function Dippr_102_Temperature
     (C : Coefficients_4; Y, T_Lo, T_Hi : Real) return Result;
   function Dippr_104_Temperature
     (C : Coefficients_5; Y, T_Lo, T_Hi : Real) return Result;
   function Dippr_105_Temperature
     (C : Coefficients_4; Y, T_Lo, T_Hi : Real) return Result;
   --  Positive finite tc is checked after c; then t_hi<=tc.
   function Dippr_106_Temperature
     (C : Coefficients_5; Tc, Y, T_Lo, T_Hi : Real) return Result;
   function Dippr_107_Temperature
     (C : Coefficients_5; Y, T_Lo, T_Hi : Real) return Result;
end Ricemath_Chem_Props.Inverse;
