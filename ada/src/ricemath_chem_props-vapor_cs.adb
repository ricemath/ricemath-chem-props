with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Chem_Props.Vapor_Cs
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   Infinity : constant Long_Float :=
     Long_Float'Last * Long_Float'Value ("2.0");
   Atm      : constant Long_Float := 101_325.0;  --  1 atm in Pa.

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

   function Poly (A, B, C, D, Tr : Long_Float) return Long_Float
   is (((A - B / Tr) - C * Ln (Tr)) + D * N.Power (Tr, 6.0));

   function F0 (Tr : Long_Float) return Long_Float
   is (Poly (5.92714, 6.09648, 1.28862, 0.169_347, Tr));

   function F1 (Tr : Long_Float) return Long_Float
   is (Poly (15.2518, 15.6875, 13.4721, 0.43577, Tr));

   --  The checks of the pressure functions, in the order of the signature.
   function Pressure_Checks (Tc, Pc, Omega, T : Real) return Numeric_Result
   is (Or_Else
         (Or_Else
            (Or_Else (N.Check ("tc", F64 (Tc)), N.Check ("pc", F64 (Pc))),
             N.Check ("omega", F64 (Omega), False)),
          N.Check ("t", F64 (T), True, F64 (Tc))));

   function Lee_Kesler_Pressure (Tc, Pc, Omega, T : Real) return Result is
      Check : constant Numeric_Result := Pressure_Checks (Tc, Pc, Omega, T);
      Tr    : constant Long_Float := F64 (T) / F64 (Tc);
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      return
        N.Finish (F64 (Pc) * N.Exponential (F0 (Tr) + F64 (Omega) * F1 (Tr)));
   end Lee_Kesler_Pressure;

   function Ambrose_Walton_Pressure (Tc, Pc, Omega, T : Real) return Result is
      Check : constant Numeric_Result := Pressure_Checks (Tc, Pc, Omega, T);
      Tr    : constant Long_Float := F64 (T) / F64 (Tc);
      Tau   : constant Long_Float := (F64 (Tc) - F64 (T)) / F64 (Tc);
      W     : constant Long_Float := F64 (Omega);
      function G (Q0, Q1, Q2, Q3 : Long_Float) return Long_Float
      is ((((Q0 * Tau + Q1 * N.Power (Tau, 1.5)) + Q2 * N.Power (Tau, 2.5))
           + Q3 * N.Power (Tau, 5.0))
          / Tr);
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      return
        N.Finish
          (F64 (Pc)
           * N.Exponential
               ((G (-5.97616, 1.29874, -0.60394, -1.06841)
                 + W * G (-5.03365, 1.11505, -5.41217, -7.46628))
                + (W * W) * G (-0.64771, 2.41539, -4.26979, 3.25259)));
   end Ambrose_Walton_Pressure;

   function Acentric_Factor (Pc, Psat : Real) return Result is
      Check : constant Numeric_Result :=
        Or_Else (N.Check ("pc", F64 (Pc)), N.Check ("psat", F64 (Psat)));
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      end if;
      declare
         Q : constant Long_Float := F64 (Psat) / F64 (Pc);
         L : constant Long_Float :=
           (if Q > 0.0 and then Q <= Long_Float'Last
            then Math.Log (Q, 10.0)
            else Ln (Q) / Ln (10.0));
      begin
         return N.Finish (-L - 1.0, False);
      end;
   end Acentric_Factor;

   function Lee_Kesler_Acentric (Tc, Pc, Tb : Real) return Result is
      Check : constant Numeric_Result :=
        Or_Else
          (Or_Else (N.Check ("tc", F64 (Tc)), N.Check ("pc", F64 (Pc))),
           N.Check ("tb", F64 (Tb)));
   begin
      if not Check.Ok then
         return N.Fail (Check.Err);
      elsif F64 (Tb) >= F64 (Tc) then
         return N.Fail (Invalid ("tb", "must be less than tc"));
      end if;
      declare
         Th : constant Long_Float := F64 (Tb) / F64 (Tc);
      begin
         return N.Finish ((Ln (Atm / F64 (Pc)) - F0 (Th)) / F1 (Th), False);
      end;
   end Lee_Kesler_Acentric;

   function Low (M : U.Measured) return Boolean
   is (U.Below (F64 (M.Value), F64 (M.Std_Dev), 0.0));

   --  The Lee-Kesler terms and their slopes in the reduced temperature.
   procedure Terms (Tr : Long_Float; Fa, Fb, Da, Db : out Long_Float) is
      T5 : constant Long_Float := N.Power (Tr, 5.0);
   begin
      Fa := F0 (Tr);
      Fb := F1 (Tr);
      Da := ((6.09648 / (Tr * Tr)) - 1.28862 / Tr) + (6.0 * 0.169_347) * T5;
      Db := ((15.6875 / (Tr * Tr)) - 13.4721 / Tr) + (6.0 * 0.43577) * T5;
   end Terms;

   --  Gradient of a pressure function from the slopes of ln p.
   function Pressure_Grad
     (Tc, Pc, T, Dtr, Dom, P : Long_Float) return U.Gradient_Array
   is ([Real (P * Dtr * (-T / (Tc * Tc))),
        Real (P / Pc),
        Real (P * Dom),
        Real (P * Dtr / Tc)]);

   function Pressure_Note
     (V : U.Measured_Array; R : U.Matrix_Access) return String
   is
      Tc  : U.Measured renames V (1);
      Pc  : U.Measured renames V (2);
      T   : U.Measured renames V (4);
      Gap : constant Long_Float :=
        U.Linear_Std_Dev ([-1.0, 0.0, 0.0, 1.0], V, R);
   begin
      return
        (if Low (Tc)
         then "tc"
         elsif Low (Pc)
         then "pc"
         elsif Low (T) or else F64 (T.Value) - F64 (Tc.Value) + 2.0 * Gap > 0.0
         then "t"
         else "");
   end Pressure_Note;

   function Lee_Kesler_Pressure
     (Tc, Pc, Omega, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Pc, Omega, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Lee_Kesler_Pressure (Tc.Value, Pc.Value, Omega.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C              : constant Long_Float := F64 (Tc.Value);
            Pp             : constant Long_Float := F64 (Pc.Value);
            Om             : constant Long_Float := F64 (Omega.Value);
            Tt             : constant Long_Float := F64 (T.Value);
            Fa, Fb, Da, Db : Long_Float;
         begin
            Terms (Tt / C, Fa, Fb, Da, Db);
            declare
               Pr : constant Long_Float := Pp * N.Exponential (Fa + Om * Fb);
            begin
               return
                 U.Build
                   (P.Item,
                    Pressure_Grad (C, Pp, Tt, Da + Om * Db, Fb, Pr),
                    V,
                    R,
                    Pressure_Note (V, R));
            end;
         end;
      end;
   end Lee_Kesler_Pressure;

   function Ambrose_Walton_Pressure
     (Tc, Pc, Omega, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Pc, Omega, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Ambrose_Walton_Pressure (Tc.Value, Pc.Value, Omega.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            type Row is array (1 .. 4) of Long_Float;
            type Rows is array (1 .. 3) of Row;
            Q     : constant Rows :=
              [[-5.97616, 1.29874, -0.60394, -1.06841],
               [-5.03365, 1.11505, -5.41217, -7.46628],
               [-0.64771, 2.41539, -4.26979, 3.25259]];
            C     : constant Long_Float := F64 (Tc.Value);
            Pp    : constant Long_Float := F64 (Pc.Value);
            Om    : constant Long_Float := F64 (Omega.Value);
            Tt    : constant Long_Float := F64 (T.Value);
            Tr    : constant Long_Float := Tt / C;
            Tau   : constant Long_Float := (C - Tt) / C;
            P15   : constant Long_Float := N.Power (Tau, 1.5);
            P25   : constant Long_Float := N.Power (Tau, 2.5);
            P5    : constant Long_Float := N.Power (Tau, 5.0);
            G, Dg : array (1 .. 3) of Long_Float;
         begin
            for I in 1 .. 3 loop
               declare
                  Num  : constant Long_Float :=
                    ((Q (I) (1) * Tau + Q (I) (2) * P15) + Q (I) (3) * P25)
                    + Q (I) (4) * P5;
                  Dnum : constant Long_Float :=
                    ((Q (I) (1) + 1.5 * Q (I) (2) * Math.Sqrt (Tau))
                     + 2.5 * Q (I) (3) * P15)
                    + 5.0 * Q (I) (4) * N.Power (Tau, 4.0);
               begin
                  G (I) := Num / Tr;
                  Dg (I) := -Dnum / Tr - Num / (Tr * Tr);
               end;
            end loop;
            declare
               Pr : constant Long_Float :=
                 Pp * N.Exponential ((G (1) + Om * G (2)) + (Om * Om) * G (3));
            begin
               return
                 U.Build
                   (P.Item,
                    Pressure_Grad
                      (C,
                       Pp,
                       Tt,
                       (Dg (1) + Om * Dg (2)) + (Om * Om) * Dg (3),
                       G (2) + 2.0 * Om * G (3),
                       Pr),
                    V,
                    R,
                    Pressure_Note (V, R));
            end;
         end;
      end;
   end Ambrose_Walton_Pressure;

   function Acentric_Factor
     (Pc, Psat : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      V : constant U.Measured_Array := [Pc, Psat];
   begin
      U.Check (V, R);
      declare
         P : constant Result := Acentric_Factor (Pc.Value, Psat.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            K : constant Long_Float := 2.302_585_092_994_045_684;
         begin
            return
              U.Build
                (P.Item,
                 [Real (1.0 / (F64 (Pc.Value) * K)),
                  Real (-1.0 / (F64 (Psat.Value) * K))],
                 V,
                 R,
                 (if Low (Pc) then "pc" elsif Low (Psat) then "psat" else ""));
         end;
      end;
   end Acentric_Factor;

   function Lee_Kesler_Acentric
     (Tc, Pc, Tb : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Pc, Tb];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Lee_Kesler_Acentric (Tc.Value, Pc.Value, Tb.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C              : constant Long_Float := F64 (Tc.Value);
            Pp             : constant Long_Float := F64 (Pc.Value);
            B              : constant Long_Float := F64 (Tb.Value);
            Fa, Fb, Da, Db : Long_Float;
         begin
            Terms (B / C, Fa, Fb, Da, Db);
            declare
               Om    : constant Long_Float := (Ln (Atm / Pp) - Fa) / Fb;
               Dth   : constant Long_Float := -(Da + Om * Db) / Fb;
               Sd_F1 : constant Long_Float :=
                 U.Linear_Std_Dev
                   ([Real (Db * (-B / (C * C))), 0.0, Real (Db / C)], V, R);
               Gap   : constant Long_Float :=
                 U.Linear_Std_Dev ([-1.0, 0.0, 1.0], V, R);
            begin
               return
                 U.Build
                   (P.Item,
                    [Real (Dth * (-B / (C * C))),
                     Real (-1.0 / (Pp * Fb)),
                     Real (Dth / C)],
                    V,
                    R,
                    (if Low (Tc)
                     then "tc"
                     elsif Low (Pc)
                     then "pc"
                     elsif Low (Tb) or else B - C + 2.0 * Gap > 0.0
                     then "tb"
                     else ""),
                    (if abs Fb <= 2.0 * Sd_F1
                     then
                       "f1(tb / tc) is within 2 standard deviations of 0:"
                       & " the slope is not finite"
                     else ""));
            end;
         end;
      end;
   end Lee_Kesler_Acentric;
end Ricemath_Chem_Props.Vapor_Cs;
