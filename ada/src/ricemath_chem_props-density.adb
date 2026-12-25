with Ada.Numerics.Generic_Elementary_Functions;
--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Density
  with SPARK_Mode => Off
is
   type Inputs is array (Positive range <>) of Long_Float;
   function Evaluate (V : Inputs; Form : Positive) return Result is
      A                         : constant Long_Float := V (1);
      B                         : constant Long_Float := V (2);
      C                         : constant Long_Float := V (3);
      T                         : constant Long_Float := V (V'Last);
      W, Wr, Tr, Q, Tr2, V0, Vd : Long_Float;
      function Name (I : Positive) return String
      is (if I = 1
          then "tc"
          elsif I = V'Last
          then "t"
          elsif Form = 1
          then (if I = 2 then "pc" else "zra")
          elsif Form = 2
          then (if I = 2 then "zra" elsif I = 3 then "t_ref" else "v_ref")
          else (if I = 2 then "v_star" else "omega"));
   begin
      for I in V'Range loop
         declare
            Key   : constant String := Name (I);
            Check : constant Numeric_Result :=
              N.Check
                (Key,
                 V (I),
                 Key /= "omega",
                 (if Key = "t" or Key = "t_ref" then A else Long_Float'Last));
         begin
            if not Check.Ok then
               return N.Fail (Check.Err);
            end if;
         end;
      end loop;
      if Form = 3 then
         Tr := T / A;
         if Tr < 0.25 or Tr > 0.95 then
            return N.Fail (Invalid ("t", "t / tc must be in [0.25, 0.95]"));
         end if;
      end if;
      W := (A - T) / A;
      if Form = 1 then
         return
           N.Finish
             (((8.314_462_618_153_24 * A) / B)
              * N.Power (C, 1.0 + N.Power (W, 2.0 / 7.0)));
      elsif Form = 2 then
         Wr := (A - C) / A;
         return
           N.Finish
             (V (4)
              * N.Power (B, N.Power (W, 2.0 / 7.0) - N.Power (Wr, 2.0 / 7.0)));
      end if;
      Q := N.Power (W, 1.0 / 3.0);
      Tr2 := Tr * Tr;
      V0 :=
        (((1.0 + (-1.52816) * Q) + 1.43907 * (Q * Q)) + (-0.81446) * W)
        + 0.190454 * (Q * W);
      Vd :=
        (((-0.296123 + 0.386914 * Tr) + (-0.0427258) * Tr2)
         + (-0.0480645) * (Tr2 * Tr))
        / (Tr - 1.00001);
      return N.Finish ((B * V0) * (1.0 - C * Vd));
   end Evaluate;
   function F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Rackett_Volume (Tc, Pc, Zra, T : Real) return Result
   is (Evaluate ([F64 (Tc), F64 (Pc), F64 (Zra), F64 (T)], 1));
   function Rackett_Volume_Ref (Tc, Zra, T_Ref, V_Ref, T : Real) return Result
   is (Evaluate ([F64 (Tc), F64 (Zra), F64 (T_Ref), F64 (V_Ref), F64 (T)], 2));
   function Costald_Volume (Tc, V_Star, Omega, T : Real) return Result
   is (Evaluate ([F64 (Tc), F64 (V_Star), F64 (Omega), F64 (T)], 3));

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   Inf : constant Long_Float := Long_Float'Last * Long_Float'Value ("2.0");
   E   : constant Long_Float := 2.0 / 7.0;

   --  w^(2/7) and its slope in w; no finite slope at w <= 0.
   procedure Pow_E (W : Long_Float; Value, Slope : out Long_Float) is
   begin
      if W > 0.0 then
         Value := N.Power (W, E);
         Slope := E * N.Power (W, E - 1.0);
      else
         Value := 0.0;
         Slope := Inf;
      end if;
   end Pow_E;

   --  A * B, with 0 when A is 0.
   function Mul0 (A, B : Long_Float) return Long_Float
   is (if A = 0.0 then 0.0 else A * B);

   function Rackett_Volume
     (Tc, Pc, Zra, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Pc, Zra, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Rackett_Volume (Tc.Value, Pc.Value, Zra.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C       : constant Long_Float := F64 (Tc.Value);
            Tt      : constant Long_Float := F64 (T.Value);
            W       : constant Long_Float := (C - Tt) / C;
            We, Dwe : Long_Float;
         begin
            Pow_E (W, We, Dwe);
            declare
               Pw   : constant Long_Float := 1.0 + We;
               Vol  : constant Long_Float :=
                 ((8.314_462_618_153_24 * C) / F64 (Pc.Value))
                 * N.Power (F64 (Zra.Value), Pw);
               Dp   : constant Long_Float := Vol * Math.Log (F64 (Zra.Value));
               Wsd  : constant Long_Float :=
                 U.Linear_Std_Dev ([1.0, 0.0, 0.0, -1.0], V, R);
               Warn : constant String :=
                 (if U.Below (C, F64 (Tc.Std_Dev), 0.0)
                  then "tc"
                  elsif U.Below (F64 (Pc.Value), F64 (Pc.Std_Dev), 0.0)
                  then "pc"
                  elsif U.Below (F64 (Zra.Value), F64 (Zra.Std_Dev), 0.0)
                  then "zra"
                  elsif U.Below (Tt, F64 (T.Std_Dev), 0.0)
                    or else C - Tt - 2.0 * Wsd < 0.0
                  then "t"
                  else "");
            begin
               return
                 U.Build
                   (P.Item,
                    [Real (Vol / C + Mul0 (Dp, Dwe * (Tt / (C * C)))),
                     Real (-Vol / F64 (Pc.Value)),
                     Real (Vol * Pw / F64 (Zra.Value)),
                     Real (Mul0 (Dp, Dwe * (-1.0 / C)))],
                    V,
                    R,
                    Warn);
            end;
         end;
      end;
   end Rackett_Volume;

   function Rackett_Volume_Ref
     (Tc, Zra, T_Ref, V_Ref, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Zra, T_Ref, V_Ref, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Rackett_Volume_Ref
             (Tc.Value, Zra.Value, T_Ref.Value, V_Ref.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C                : constant Long_Float := F64 (Tc.Value);
            Z                : constant Long_Float := F64 (Zra.Value);
            Tr               : constant Long_Float := F64 (T_Ref.Value);
            Vr               : constant Long_Float := F64 (V_Ref.Value);
            Tt               : constant Long_Float := F64 (T.Value);
            We, Dwe, Wr, Dwr : Long_Float;
         begin
            Pow_E ((C - Tt) / C, We, Dwe);
            Pow_E ((C - Tr) / C, Wr, Dwr);
            declare
               Zp   : constant Long_Float := N.Power (Z, We - Wr);
               Vol  : constant Long_Float := Vr * Zp;
               Dv   : constant Long_Float := Vol * Math.Log (Z);
               Dt   : constant Long_Float := Dwe * (-1.0 / C);
               Dtr  : constant Long_Float := -(Dwr * (-1.0 / C));
               Dtc  : constant Long_Float :=
                 Dwe * (Tt / (C * C)) - Dwr * (Tr / (C * C));
               Wsd  : constant Long_Float :=
                 U.Linear_Std_Dev ([1.0, 0.0, 0.0, 0.0, -1.0], V, R);
               Rsd  : constant Long_Float :=
                 U.Linear_Std_Dev ([1.0, 0.0, -1.0, 0.0, 0.0], V, R);
               Warn : constant String :=
                 (if U.Below (C, F64 (Tc.Std_Dev), 0.0)
                  then "tc"
                  elsif U.Below (Z, F64 (Zra.Std_Dev), 0.0)
                  then "zra"
                  elsif U.Below (Tr, F64 (T_Ref.Std_Dev), 0.0)
                    or else C - Tr - 2.0 * Rsd < 0.0
                  then "t_ref"
                  elsif U.Below (Vr, F64 (V_Ref.Std_Dev), 0.0)
                  then "v_ref"
                  elsif U.Below (Tt, F64 (T.Std_Dev), 0.0)
                    or else C - Tt - 2.0 * Wsd < 0.0
                  then "t"
                  else "");
            begin
               return
                 U.Build
                   (P.Item,
                    [Real (Mul0 (Dv, Dtc)),
                     Real (Vr * (We - Wr) * N.Power (Z, We - Wr - 1.0)),
                     Real (Mul0 (Dv, Dtr)),
                     Real (Zp),
                     Real (Mul0 (Dv, Dt))],
                    V,
                    R,
                    Warn);
            end;
         end;
      end;
   end Rackett_Volume_Ref;

   function Costald_Volume
     (Tc, V_Star, Omega, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, V_Star, Omega, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Costald_Volume (Tc.Value, V_Star.Value, Omega.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            C    : constant Long_Float := F64 (Tc.Value);
            Tt   : constant Long_Float := F64 (T.Value);
            Vs   : constant Long_Float := F64 (V_Star.Value);
            Om   : constant Long_Float := F64 (Omega.Value);
            Tr   : constant Long_Float := Tt / C;
            Tr2  : constant Long_Float := Tr * Tr;
            Wv   : constant Long_Float := (C - Tt) / C;
            W13  : constant Long_Float := N.Power (Wv, 1.0 / 3.0);
            V0   : constant Long_Float :=
              (((1.0 + (-1.52816) * W13) + 1.43907 * (W13 * W13))
               + (-0.81446) * Wv)
              + 0.190_454 * (W13 * Wv);
            Dv0  : constant Long_Float :=
              -1.52816 / (3.0 * W13 * W13)
              + 1.43907 * 2.0 / (3.0 * W13)
              + (-0.81446)
              + 0.190_454 * 4.0 / 3.0 * W13;
            Nu   : constant Long_Float :=
              ((-0.296_123 + 0.386_914 * Tr) + (-0.042_725_8) * Tr2)
              + (-0.048_064_5) * (Tr2 * Tr);
            Dn   : constant Long_Float :=
              0.386_914 - 2.0 * 0.042_725_8 * Tr - 3.0 * 0.048_064_5 * Tr2;
            Den  : constant Long_Float := Tr - 1.00001;
            Vd   : constant Long_Float := Nu / Den;
            Dvd  : constant Long_Float := (Dn * Den - Nu) / (Den * Den);
            F    : constant Long_Float := 1.0 - Om * Vd;
            Dtr  : constant Long_Float := Vs * (-Dv0 * F - V0 * Om * Dvd);
            Sd   : constant Long_Float :=
              U.Linear_Std_Dev
                ([Real (-Tt / (C * C)), 0.0, 0.0, Real (1.0 / C)], V, R);
            Warn : constant String :=
              (if U.Below (C, F64 (Tc.Std_Dev), 0.0)
               then "tc"
               elsif U.Below (Vs, F64 (V_Star.Std_Dev), 0.0)
               then "v_star"
               elsif U.Below (Tr, Sd, 0.25)
                 or else Tr + 2.0 * Sd > 0.95
                 or else U.Below (Tt, F64 (T.Std_Dev), 0.0)
               then "t"
               else "");
         begin
            return
              U.Build
                (P.Item,
                 [Real (Dtr * (-Tt / (C * C))),
                  Real (V0 * F),
                  Real (-Vs * V0 * Vd),
                  Real (Dtr / C)],
                 V,
                 R,
                 Warn);
         end;
      end;
   end Costald_Volume;
end Ricemath_Chem_Props.Density;
