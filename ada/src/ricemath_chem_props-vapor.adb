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
end Ricemath_Chem_Props.Vapor;
