with Ada.Numerics.Generic_Elementary_Functions;
--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Constantinou_Gani
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   function Estimate
     (Sum : Real; Form : Positive; Factor : Long_Float := 0.0) return Result
   is
      S : constant Long_Float := Long_Float (Sum);
      C : constant Numeric_Result :=
        N.Check ("sum", S, Form /= 2 and Form /= 3);
      D : constant Long_Float := S + 0.10022;
   begin
      if not C.Ok then
         return N.Fail (C.Err);
      end if;
      return
        N.Finish
          (case Form is
             when 1      => Factor * Math.Log (S),
             when 2      => (1.0 / (D * D) + 1.3705) * 1.0e5,
             when 3      => (S - 0.00435) * 1.0e-3,
             when others =>
               0.4085 * N.Power (Math.Log (S + 1.1507), 1.0 / 0.5050));
   end Estimate;
   function Cg_Tc (Sum : Real) return Result
   is (Estimate (Sum, 1, 181.128));
   function Cg_Pc (Sum : Real) return Result
   is (Estimate (Sum, 2));
   function Cg_Vc (Sum : Real) return Result
   is (Estimate (Sum, 3));
   function Cg_Tb (Sum : Real) return Result
   is (Estimate (Sum, 1, 204.359));
   function Cg_Tm (Sum : Real) return Result
   is (Estimate (Sum, 1, 102.425));
   function Cg_Omega (Sum : Real) return Result
   is (Estimate (Sum, 4));

   function F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Sum_Form
     (P     : Result;
      Sum   : U.Measured;
      R     : U.Matrix_Access;
      Slope : Long_Float;
      Low   : Long_Float;
      Pole  : String := "") return U.Propagated
   is
      V : constant U.Measured_Array := [1 => Sum];
   begin
      U.Check (V, R);
      if not P.Ok then
         raise U.Uncertain_Error with Message (P.Err);
      end if;
      return
        U.Build
          (P.Item,
           [1 => Real (Slope)],
           V,
           R,
           (if U.Below (F64 (Sum.Value), F64 (Sum.Std_Dev), Low)
            then "sum"
            else ""),
           Pole);
   end Sum_Form;

   function Cg_Tc
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      S : constant Long_Float := F64 (Sum.Value);
   begin
      return Sum_Form (Cg_Tc (Sum.Value), Sum, R, 181.128 / S, 1.0);
   end Cg_Tc;

   function Cg_Tb
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      S : constant Long_Float := F64 (Sum.Value);
   begin
      return Sum_Form (Cg_Tb (Sum.Value), Sum, R, 204.359 / S, 1.0);
   end Cg_Tb;

   function Cg_Tm
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      S : constant Long_Float := F64 (Sum.Value);
   begin
      return Sum_Form (Cg_Tm (Sum.Value), Sum, R, 102.425 / S, 1.0);
   end Cg_Tm;

   function Cg_Pc
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      D : constant Long_Float := F64 (Sum.Value) + 0.10022;
   begin
      return
        Sum_Form
          (Cg_Pc (Sum.Value),
           Sum,
           R,
           -2.0e5 / (D * D * D),
           Long_Float'First,
           (if abs D <= 2.0 * F64 (Sum.Std_Dev)
            then "sum is within 2 std_dev of the pole at -0.10022"
            else ""));
   end Cg_Pc;

   function Cg_Vc
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is (Sum_Form (Cg_Vc (Sum.Value), Sum, R, 1.0e-3, 0.00435));

   function Cg_Omega
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      A  : constant Long_Float := F64 (Sum.Value) + 1.1507;
      Pw : constant Long_Float := 1.0 / 0.5050;
   begin
      return
        Sum_Form
          (Cg_Omega (Sum.Value),
           Sum,
           R,
           (if A > 0.0 and then Math.Log (A) > 0.0
            then 0.4085 * Pw * N.Power (Math.Log (A), Pw - 1.0) / A
            else Long_Float'Last * Long_Float'Value ("2.0")),
           0.0);
   end Cg_Omega;
end Ricemath_Chem_Props.Constantinou_Gani;
