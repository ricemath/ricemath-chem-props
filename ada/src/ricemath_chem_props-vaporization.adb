with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Chem_Props.Vaporization
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   package K is new Real_Constants (Real);
   Infinity : constant Long_Float :=
     Long_Float'Last * Long_Float'Value ("2.0");
   R        : constant Long_Float := K.Gas_Constant_64;  --  J/(mol K).
   K_R      : constant Long_Float := R;

   function F64 (X : Real) return Long_Float
   is (Long_Float (X));

   --  Log of a positive value, or +inf. Log 0 is -inf, as in C.
   function Ln (X : Long_Float) return Long_Float
   is (if X = 0.0
       then -Infinity
       elsif X > Long_Float'Last
       then X
       else Math.Log (X));

   --  The first failed check, else the last one.
   function Or_Else (A, B : Numeric_Result) return Numeric_Result
   is (if A.Ok then B else A);

   --  A failed "X must be less than Limit" check, else an Ok value.
   function Below (Name : String; X, Limit : Long_Float) return Numeric_Result
   is (if X >= Limit
       then
         (False,
          Invalid_Input,
          Name'Length,
          Name'Length + 21,
          Invalid (Name, Name & " must be less than tc"))
       else (True, Invalid_Input, 0, 0, X));

   function Watson_Enthalpy
     (Tc, T_Ref, H_Ref, Exponent, T : Real) return Result
   is
      C     : constant Long_Float := F64 (Tc);
      Check : constant Numeric_Result :=
        Or_Else
          (Or_Else
             (Or_Else
                (Or_Else
                   (Or_Else
                      (N.Check ("tc", C), N.Check ("t_ref", F64 (T_Ref))),
                    Below ("t_ref", F64 (T_Ref), C)),
                 N.Check ("h_ref", F64 (H_Ref))),
              N.Check ("n", F64 (Exponent))),
           N.Check ("t", F64 (T), True, C));
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      return
        N.Finish
          (F64 (H_Ref)
           * N.Power
               ((F64 (Tc) - F64 (T)) / (F64 (Tc) - F64 (T_Ref)),
                F64 (Exponent)));
   end Watson_Enthalpy;

   function Pitzer_Enthalpy (Tc, Omega, T : Real) return Result is
      Check : constant Numeric_Result :=
        Or_Else
          (Or_Else
             (N.Check ("tc", F64 (Tc)), N.Check ("omega", F64 (Omega), False)),
           N.Check ("t", F64 (T), True, F64 (Tc)));
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         W : constant Long_Float := (F64 (Tc) - F64 (T)) / F64 (Tc);
      begin
         return
           N.Finish
             ((R * F64 (Tc))
              * (7.08
                 * N.Power (W, 0.354)
                 + (10.95 * F64 (Omega)) * N.Power (W, 0.456)));
      end;
   end Pitzer_Enthalpy;

   --  The checks of the two boiling-point methods.
   function Boiling_Checks (Tc, Pc, Tb : Real) return Numeric_Result
   is (Or_Else
         (Or_Else
            (Or_Else (N.Check ("tc", F64 (Tc)), N.Check ("pc", F64 (Pc))),
             N.Check ("tb", F64 (Tb))),
          Below ("tb", F64 (Tb), F64 (Tc))));

   function Riedel_Enthalpy (Tc, Pc, Tb : Real) return Result is
      Check : constant Numeric_Result := Boiling_Checks (Tc, Pc, Tb);
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         Tbr : constant Long_Float := F64 (Tb) / F64 (Tc);
         Kf  : constant Long_Float := ((1.093 * R) * F64 (Tc)) * Tbr;
      begin
         return
           N.Finish (Kf * ((Ln (F64 (Pc) / 1.0e5) - 1.013) / (0.930 - Tbr)));
      end;
   end Riedel_Enthalpy;

   function Chen_Enthalpy (Tc, Pc, Tb : Real) return Result is
      Check : constant Numeric_Result := Boiling_Checks (Tc, Pc, Tb);
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         Tbr : constant Long_Float := F64 (Tb) / F64 (Tc);
         Kf  : constant Long_Float := (R * F64 (Tc)) * Tbr;
         Num : constant Long_Float :=
           (3.978 * Tbr - 3.958) + 1.555 * Ln (F64 (Pc) / 1.0e5);
      begin
         return N.Finish (Kf * (Num / (1.07 - Tbr)));
      end;
   end Chen_Enthalpy;

   function Low (M : U.Measured) return Boolean
   is (U.Below (F64 (M.Value), F64 (M.Std_Dev), 0.0));

   function Watson_Enthalpy
     (Tc, T_Ref, H_Ref, Exponent, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, T_Ref, H_Ref, Exponent, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Watson_Enthalpy
             (Tc.Value, T_Ref.Value, H_Ref.Value, Exponent.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C    : constant Long_Float := F64 (Tc.Value);
            Tr   : constant Long_Float := F64 (T_Ref.Value);
            Hr   : constant Long_Float := F64 (H_Ref.Value);
            E    : constant Long_Float := F64 (Exponent.Value);
            Tt   : constant Long_Float := F64 (T.Value);
            W    : constant Long_Float := (C - Tt) / (C - Tr);
            H    : constant Long_Float := Hr * N.Power (W, E);
            Gref : constant Long_Float :=
              U.Linear_Std_Dev ([-1.0, 1.0, 0.0, 0.0, 0.0], V, R);
            Gt   : constant Long_Float :=
              U.Linear_Std_Dev ([-1.0, 0.0, 0.0, 0.0, 1.0], V, R);
         begin
            return
              U.Build
                (P.Item,
                 [Real (H * E * (1.0 / (C - Tt) - 1.0 / (C - Tr))),
                  Real ((H * E) / (C - Tr)),
                  Real (H / Hr),
                  Real (H * Math.Log (W)),
                  Real (-(H * E) / (C - Tt))],
                 V,
                 R,
                 (if Low (Tc)
                  then "tc"
                  elsif Low (T_Ref) or else Tr - C + 2.0 * Gref > 0.0
                  then "t_ref"
                  elsif Low (H_Ref)
                  then "h_ref"
                  elsif Low (Exponent)
                  then "n"
                  elsif Low (T) or else Tt - C + 2.0 * Gt > 0.0
                  then "t"
                  else ""));
         end;
      end;
   end Watson_Enthalpy;

   function Pitzer_Enthalpy
     (Tc, Omega, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Omega, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Pitzer_Enthalpy (Tc.Value, Omega.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C   : constant Long_Float := F64 (Tc.Value);
            Om  : constant Long_Float := F64 (Omega.Value);
            Tt  : constant Long_Float := F64 (T.Value);
            W   : constant Long_Float := (C - Tt) / C;
            S   : constant Long_Float :=
              7.08 * N.Power (W, 0.354) + (10.95 * Om) * N.Power (W, 0.456);
            Ds  : constant Long_Float :=
              (7.08 * 0.354)
              * N.Power (W, 0.354 - 1.0)
              + ((10.95 * Om) * 0.456) * N.Power (W, 0.456 - 1.0);
            Gap : constant Long_Float :=
              U.Linear_Std_Dev ([-1.0, 0.0, 1.0], V, R);
         begin
            return
              U.Build
                (P.Item,
                 [Real (K_R * S + (K_R * C) * Ds * (Tt / (C * C))),
                  Real ((K_R * C) * 10.95 * N.Power (W, 0.456)),
                  Real (-K_R * Ds)],
                 V,
                 R,
                 (if Low (Tc)
                  then "tc"
                  elsif Low (T) or else Tt - C + 2.0 * Gap > 0.0
                  then "t"
                  else ""));
         end;
      end;
   end Pitzer_Enthalpy;

   --  Shared by Riedel and Chen.
   function Boiling
     (Tc, Pc, Tb : U.Measured; R : U.Matrix_Access) return String
   is
      V   : constant U.Measured_Array := [Tc, Pc, Tb];
      Gap : constant Long_Float := U.Linear_Std_Dev ([-1.0, 0.0, 1.0], V, R);
   begin
      return
        (if Low (Tc)
         then "tc"
         elsif Low (Pc)
         then "pc"
         elsif Low (Tb)
           or else F64 (Tb.Value) - F64 (Tc.Value) + 2.0 * Gap > 0.0
         then "tb"
         else "");
   end Boiling;

   function Riedel_Enthalpy
     (Tc, Pc, Tb : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Pc, Tb];
   begin
      U.Check (V, R);
      declare
         P : constant Result := Riedel_Enthalpy (Tc.Value, Pc.Value, Tb.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C  : constant Long_Float := F64 (Tc.Value);
            Pp : constant Long_Float := F64 (Pc.Value);
            B  : constant Long_Float := F64 (Tb.Value);
            D  : constant Long_Float := 0.930 - B / C;
            A  : constant Long_Float := Ln (Pp / 1.0e5) - 1.013;
            H  : constant Long_Float := ((1.093 * K_R) * B * A) / D;
            Sd : constant Long_Float :=
              U.Linear_Std_Dev
                ([Real (B / (C * C)), 0.0, Real (-1.0 / C)], V, R);
         begin
            return
              U.Build
                (P.Item,
                 [Real (-(H / D) * (B / (C * C))),
                  Real (((1.093 * K_R) * B) / (D * Pp)),
                  Real (H / B + H / (D * C))],
                 V,
                 R,
                 Boiling (Tc, Pc, Tb, R),
                 (if abs D <= 2.0 * Sd
                  then
                    "0.930 - tb / tc is within 2 standard deviations of 0:"
                    & " the slope is not finite"
                  else ""));
         end;
      end;
   end Riedel_Enthalpy;

   function Chen_Enthalpy
     (Tc, Pc, Tb : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Pc, Tb];
   begin
      U.Check (V, R);
      declare
         P : constant Result := Chen_Enthalpy (Tc.Value, Pc.Value, Tb.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C   : constant Long_Float := F64 (Tc.Value);
            Pp  : constant Long_Float := F64 (Pc.Value);
            B   : constant Long_Float := F64 (Tb.Value);
            Tbr : constant Long_Float := B / C;
            D   : constant Long_Float := 1.07 - Tbr;
            Num : constant Long_Float :=
              (3.978 * Tbr - 3.958) + 1.555 * Ln (Pp / 1.0e5);
            H   : constant Long_Float := (K_R * B * Num) / D;
         begin
            return
              U.Build
                (P.Item,
                 [Real
                    ((K_R * B)
                     * (-(3.978 * B) / (C * C * D)
                        - (Num * B) / (C * C * D * D))),
                  Real (((K_R * B) * 1.555) / (Pp * D)),
                  Real (H / B + (K_R * B) * (3.978 / (C * D)) + H / (D * C))],
                 V,
                 R,
                 Boiling (Tc, Pc, Tb, R));
         end;
      end;
   end Chen_Enthalpy;
end Ricemath_Chem_Props.Vaporization;
