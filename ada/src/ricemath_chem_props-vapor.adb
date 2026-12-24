with Ada.Numerics.Generic_Elementary_Functions;

--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Vapor
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   type Inputs is array (Positive range <>) of Long_Float;
   --  Ada power can flush subnormals. Square a normal half power to keep them.
   function Ten_Power (X : Long_Float) return Long_Float is
      Half : Long_Float;
   begin
      if X < 0.0 then
         Half := N.Power (10.0, X / 2.0);
         return Half * Half;
      end if;
      return N.Power (10.0, X);
   end Ten_Power;
   function Antoine (V : Inputs; Inverse : Boolean) return Result is
      A : constant Long_Float := V (1);
      B : constant Long_Float := V (2);
      C : constant Long_Float := V (3);
      X : constant Long_Float := V (4);
      Q : Long_Float;
      function Name (I : Positive) return String
      is (case I is
            when 1      => "a",
            when 2      => "b",
            when 3      => "c",
            when others => (if Inverse then "p" else "t"));
   begin
      for I in V'Range loop
         declare
            Check : constant Numeric_Result :=
              N.Check (Name (I), V (I), I = 4 and Inverse);
         begin
            if not Check.Ok then
               return N.Fail (Check.Err);
            end if;
         end;
      end loop;
      if not Inverse then
         Q := X + C;
         if Q <= 0.0 then
            return N.Fail (Invalid ("t", "t + c must be greater than 0"));
         end if;
         return N.Finish (Ten_Power (A - B / Q));
      end if;
      Q := B / (A - Math.Log (X, 10.0));
      if Q /= Q or else Q <= 0.0 then
         return
           N.Fail
             (Absent
                ("no temperature of the Antoine equation gives this pressure"));
      end if;
      return N.Finish (Q - C, False);
   end Antoine;
   function Wagner
     (Coef : Coefficients_4; V : Inputs; E3, E4 : Long_Float) return Result
   is
      Tc     : constant Long_Float := V (1);
      Pc     : constant Long_Float := V (2);
      T      : constant Long_Float := V (3);
      Tau, S : Long_Float;
      function Name (I : Positive) return String
      is (case I is
            when 1      => "tc",
            when 2      => "pc",
            when others => "t");
   begin
      for C of Coef loop
         declare
            Check : constant Numeric_Result :=
              N.Check ("coef", Long_Float (C), False);
         begin
            if not Check.Ok then
               return N.Fail (Check.Err);
            end if;
         end;
      end loop;
      for I in V'Range loop
         declare
            Check : constant Numeric_Result :=
              N.Check
                (Name (I),
                 V (I),
                 True,
                 (if I = 3 then Tc else Long_Float'Last));
         begin
            if not Check.Ok then
               return N.Fail (Check.Err);
            end if;
         end;
      end loop;
      Tau := (Tc - T) / Tc;
      S :=
        ((Long_Float (Coef (1))
          * Tau
          + Long_Float (Coef (2)) * N.Power (Tau, 1.5))
         + Long_Float (Coef (3)) * N.Power (Tau, E3))
        + Long_Float (Coef (4)) * N.Power (Tau, E4);
      return N.Finish (Pc * N.Exponential ((Tc / T) * S));
   end Wagner;
   function F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Antoine_Pressure (A, B, C, T : Real) return Result
   is (Antoine ([F64 (A), F64 (B), F64 (C), F64 (T)], False));
   function Antoine_Temperature (A, B, C, P : Real) return Result
   is (Antoine ([F64 (A), F64 (B), F64 (C), F64 (P)], True));
   function Wagner_Pressure
     (Coef : Coefficients_4; Tc, Pc, T : Real) return Result
   is (Wagner (Coef, [F64 (Tc), F64 (Pc), F64 (T)], 2.5, 5.0));
   function Wagner36_Pressure
     (Coef : Coefficients_4; Tc, Pc, T : Real) return Result
   is (Wagner (Coef, [F64 (Tc), F64 (Pc), F64 (T)], 3.0, 6.0));

   function Near (X, S, Low : Long_Float) return Boolean
   is (X - 2.0 * S < Low);

   function Antoine_Pressure
     (A, B, C, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [A, B, C, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Antoine_Pressure (A.Value, B.Value, C.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            Q      : constant Long_Float :=
              F64 (T.Value) + F64 (C.Value);
            Slope  : constant Long_Float := F64 (P.Item) * Math.Log (10.0);
            Sum_Sd : constant Long_Float :=
              U.Linear_Std_Dev ([0.0, 0.0, 1.0, 1.0], V, R);
            Warn   : constant Boolean :=
              Near (F64 (T.Value), F64 (T.Std_Dev), 0.0)
              or else Near (Q, Sum_Sd, 0.0);
         begin
            return
              U.Combine
                (P.Item,
                 [Real (Slope),
                  Real (-Slope / Q),
                  Real (Slope * F64 (B.Value) / (Q * Q)),
                  Real (Slope * F64 (B.Value) / (Q * Q))],
                 V,
                 R,
                 (if Warn then "t" else ""));
         end;
      end;
   end Antoine_Pressure;

   function Antoine_Temperature
     (A, B, C, P : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [A, B, C, P];
   begin
      U.Check (V, R);
      declare
         T : constant Result :=
           Antoine_Temperature (A.Value, B.Value, C.Value, P.Value);
      begin
         if not T.Ok then
            raise U.Uncertain_Error with Message (T.Err);
         end if;
         declare
            Ln10 : constant Long_Float := Math.Log (10.0);
            S    : constant Long_Float :=
              F64 (A.Value) - Math.Log (F64 (P.Value), 10.0);
            Q    : constant Long_Float := F64 (B.Value) / S;
            Sd_S : constant Long_Float :=
              U.Linear_Std_Dev
                ([1.0, 0.0, 0.0, Real (-1.0 / (F64 (P.Value) * Ln10))], V, R);
            Near_P : constant Boolean :=
              Near (F64 (P.Value), F64 (P.Std_Dev), 0.0);
            Near_B : constant Boolean :=
              abs F64 (B.Value) <= 2.0 * F64 (B.Std_Dev);
            Name : constant String :=
              (if Near_P then "p" elsif Near_B then "b" else "");
            Pole : constant String :=
              (if abs S <= 2.0 * Sd_S
               then "a - log10(p) is within 2 standard deviations of 0: "
                    & "the slope is not finite"
               else "");
         begin
            return
              U.Combine
                (T.Item,
                 [Real (-Q / S),
                  Real (1.0 / S),
                  Real (-1.0),
                  Real (Q / (S * F64 (P.Value) * Ln10))],
                 V,
                 R,
                 Name,
                 Pole);
         end;
      end;
   end Antoine_Temperature;
end Ricemath_Chem_Props.Vapor;
