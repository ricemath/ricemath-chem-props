with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Characters.Handling;

package body Ricemath_Chem_Props.Transport
  with SPARK_Mode => Off
is
   subtype F64 is Long_Float;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (F64);
   function Pow (X, Y : F64) return F64 renames N.Power;
   function Exp (X : F64) return F64 renames N.Exponential;
   type Inputs is array (Positive range <>) of Real;
   function Evaluate (V : Inputs; Form : Positive) return Result is
      A     : constant F64 := F64 (V (1));
      B     : constant F64 := F64 (V (2));
      C     : constant F64 := F64 (V (3));
      Temp  : constant F64 := F64 (V (V'Last));
      R     : constant F64 := 8.314_462_618_153_24;
      function Ls return F64 is
         Tr  : constant F64 := Temp / A;
         Tr2 : constant F64 := Tr * Tr;
         E0  : constant F64 := ((1.5174 - 2.135 * Tr) + 0.75 * Tr2) * 1.0e-5;
         E1  : constant F64 := ((4.2552 - 7.674 * Tr) + 3.4 * Tr2) * 1.0e-5;
         Xi  : constant F64 :=
           ((2173.424 * Pow (A, 1.0 / 6.0)) / Math.Sqrt (F64 (V (4))))
           / Pow (B, 2.0 / 3.0);
      begin
         return (E0 + C * E1) / Xi;
      end Ls;
      function Ce return F64 is
         Ts : constant F64 := Temp / C;
         Om : constant F64 :=
           (1.16145 * Pow (Ts, -0.14874) + 0.52487 * Exp (-0.77320 * Ts))
           + 2.16178 * Exp (-2.43787 * Ts);
      begin
         return (2.669e-6 * Math.Sqrt (A * Temp)) / ((B * B) * Om);
      end Ce;
      type Key is (tc, pc, omega, mw, t, sigma, eps_k, tb, cv, eta);
      type Keys is array (1 .. 5) of Key;
      Names : constant array (1 .. 4) of Keys :=
        [[tc, pc, omega, mw, t],
         [mw, sigma, eps_k, t, t],
         [tc, tb, mw, t, t],
         [mw, cv, eta, eta, eta]];
   begin
      for I in V'Range loop
         declare
            Key : constant String :=
              Ada.Characters.Handling.To_Lower
                (Names (Positive'Min (Form, 4)) (I)'Image);
            R   : constant Numeric_Result :=
              N.Check
                (Key,
                 F64 (V (I)),
                 Key /= "omega",
                 (if Form = 3 and I = 4 then F64 (V (1)) else F64'Last));
         begin
            if not R.Ok then
               return N.Fail (R.Err);
            elsif Form = 3 and then I = 2 and then V (2) >= V (1) then
               return
                 N.Fail
                   (Invalid
                      ("tb", "must be less than the critical temperature"));
            end if;
         end;
      end loop;
      return
        N.Finish
          (case Form is
             when 1      => Ls,
             when 2      => Ce,
             when 3      =>
               ((1.11 / Math.Sqrt (C))
                * (3.0 + 20.0 * Pow ((A - Temp) / A, 2.0 / 3.0)))
               / (3.0 + 20.0 * Pow ((A - B) / A, 2.0 / 3.0)),
             when 4      => (C * (B + 2.25 * R)) / (A * 1.0e-3),
             when others => (C * (1.32 * B + 1.77 * R)) / (A * 1.0e-3));
   end Evaluate;
   function Letsou_Stiel_Viscosity (Tc, Pc, Omega, Mw, T : Real) return Result
   is (Evaluate ([Tc, Pc, Omega, Mw, T], 1));
   function Chapman_Enskog_Viscosity (Mw, Sigma, Eps_K, T : Real) return Result
   is (Evaluate ([Mw, Sigma, Eps_K, T], 2));
   function Sato_Riedel_Conductivity (Tc, Tb, Mw, T : Real) return Result
   is (Evaluate ([Tc, Tb, Mw, T], 3));
   function Eucken_Conductivity (Mw, Cv, Eta : Real) return Result
   is (Evaluate ([Mw, Cv, Eta], 4));
   function Eucken_Modified_Conductivity (Mw, Cv, Eta : Real) return Result
   is (Evaluate ([Mw, Cv, Eta], 5));

   function Low (M : U.Measured) return Boolean
   is (U.Below (F64 (M.Value), F64 (M.Std_Dev), 0.0));

   function Letsou_Stiel_Viscosity
     (Tc, Pc, Omega, Mw, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Pc, Omega, Mw, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Letsou_Stiel_Viscosity
             (Tc.Value, Pc.Value, Omega.Value, Mw.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            A    : constant F64 := F64 (Tc.Value);
            B    : constant F64 := F64 (Pc.Value);
            Om   : constant F64 := F64 (Omega.Value);
            W    : constant F64 := F64 (Mw.Value);
            Temp : constant F64 := F64 (T.Value);
            Tr   : constant F64 := Temp / A;
            Tr2  : constant F64 := Tr * Tr;
            E0   : constant F64 :=
              ((1.5174 - 2.135 * Tr) + 0.75 * Tr2) * 1.0e-5;
            E1   : constant F64 :=
              ((4.2552 - 7.674 * Tr) + 3.4 * Tr2) * 1.0e-5;
            D0   : constant F64 := (-2.135 + 1.5 * Tr) * 1.0e-5;
            D1   : constant F64 := (-7.674 + 6.8 * Tr) * 1.0e-5;
            Xi   : constant F64 :=
              ((2173.424 * Pow (A, 1.0 / 6.0)) / Math.Sqrt (W))
              / Pow (B, 2.0 / 3.0);
            Eta  : constant F64 := (E0 + Om * E1) / Xi;
            Dn   : constant F64 := (D0 + Om * D1) / Xi;
         begin
            return
              U.Build
                (P.Item,
                 [Real (Dn * (-Temp / (A * A)) - Eta / (6.0 * A)),
                  Real (Eta * (2.0 / 3.0) / B),
                  Real (E1 / Xi),
                  Real (Eta / (2.0 * W)),
                  Real (Dn / A)],
                 V,
                 R,
                 (if Low (Tc)
                  then "tc"
                  elsif Low (Pc)
                  then "pc"
                  elsif Low (Mw)
                  then "mw"
                  elsif Low (T)
                  then "t"
                  else ""));
         end;
      end;
   end Letsou_Stiel_Viscosity;

   function Chapman_Enskog_Viscosity
     (Mw, Sigma, Eps_K, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Mw, Sigma, Eps_K, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Chapman_Enskog_Viscosity
             (Mw.Value, Sigma.Value, Eps_K.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            W    : constant F64 := F64 (Mw.Value);
            Sg   : constant F64 := F64 (Sigma.Value);
            Ek   : constant F64 := F64 (Eps_K.Value);
            Temp : constant F64 := F64 (T.Value);
            Ts   : constant F64 := Temp / Ek;
            Om   : constant F64 :=
              (1.16145 * Pow (Ts, -0.14874) + 0.52487 * Exp (-0.77320 * Ts))
              + 2.16178 * Exp (-2.43787 * Ts);
            Dom  : constant F64 :=
              ((-0.14874 * 1.16145)
               * Pow (Ts, -1.14874)
               + (-0.77320 * 0.52487) * Exp (-0.77320 * Ts))
              + (-2.43787 * 2.16178) * Exp (-2.43787 * Ts);
            Eta  : constant F64 :=
              (2.669e-6 * Math.Sqrt (W * Temp)) / ((Sg * Sg) * Om);
            Q    : constant F64 := Dom / Om;
         begin
            return
              U.Build
                (P.Item,
                 [Real (Eta / (2.0 * W)),
                  Real (-2.0 * Eta / Sg),
                  Real (Eta * Q * Temp / (Ek * Ek)),
                  Real (Eta * (1.0 / (2.0 * Temp) - Q / Ek))],
                 V,
                 R,
                 (if Low (Mw)
                  then "mw"
                  elsif Low (Sigma)
                  then "sigma"
                  elsif Low (Eps_K)
                  then "eps_k"
                  elsif Low (T)
                  then "t"
                  else ""));
         end;
      end;
   end Chapman_Enskog_Viscosity;

   function Sato_Riedel_Conductivity
     (Tc, Tb, Mw, T : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Tc, Tb, Mw, T];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Sato_Riedel_Conductivity (Tc.Value, Tb.Value, Mw.Value, T.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            A    : constant F64 := F64 (Tc.Value);
            Bb   : constant F64 := F64 (Tb.Value);
            W    : constant F64 := F64 (Mw.Value);
            Temp : constant F64 := F64 (T.Value);
            E    : constant F64 := 2.0 / 3.0;
            Wt   : constant F64 := (A - Temp) / A;
            Wb   : constant F64 := (A - Bb) / A;
            Fa   : constant F64 := 3.0 + 20.0 * Pow (Wt, E);
            Fb   : constant F64 := 3.0 + 20.0 * Pow (Wb, E);
            K    : constant F64 := ((1.11 / Math.Sqrt (W)) * Fa) / Fb;
            Da   : constant F64 := 20.0 * E * Pow (Wt, E - 1.0);
            Db   : constant F64 := 20.0 * E * Pow (Wb, E - 1.0);
            Ka   : constant F64 := K / Fa * Da;
            Kb   : constant F64 := K / Fb * Db;
            Sdt  : constant F64 :=
              U.Linear_Std_Dev ([1.0, 0.0, 0.0, -1.0], V, R);
            Sdb  : constant F64 :=
              U.Linear_Std_Dev ([1.0, -1.0, 0.0, 0.0], V, R);
         begin
            return
              U.Build
                (P.Item,
                 [Real ((Ka * Temp - Kb * Bb) / (A * A)),
                  Real (Kb / A),
                  Real (-K / (2.0 * W)),
                  Real (-Ka / A)],
                 V,
                 R,
                 (if Low (Tc)
                  then "tc"
                  elsif Low (Tb)
                  then "tb"
                  elsif Low (Mw)
                  then "mw"
                  elsif Low (T)
                  then "t"
                  elsif A - Temp <= 2.0 * Sdt
                  then "t"
                  elsif A - Bb <= 2.0 * Sdb
                  then "tb"
                  else ""));
         end;
      end;
   end Sato_Riedel_Conductivity;

   --  Both Eucken forms: Modified selects the 1.32 / 1.77 constants.
   function Eucken
     (Mw, Cv, Eta : U.Measured; R : U.Matrix_Access; Modified : Boolean)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Mw, Cv, Eta];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           (if Modified
            then Eucken_Modified_Conductivity (Mw.Value, Cv.Value, Eta.Value)
            else Eucken_Conductivity (Mw.Value, Cv.Value, Eta.Value));
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            W   : constant F64 := F64 (Mw.Value);
            C   : constant F64 := F64 (Cv.Value);
            E   : constant F64 := F64 (Eta.Value);
            Gc  : constant F64 := 8.314_462_618_153_24;
            K   : constant F64 :=
              (if Modified
               then (E * (1.32 * C + 1.77 * Gc)) / (W * 1.0e-3)
               else (E * (C + 2.25 * Gc)) / (W * 1.0e-3));
            Dcv : constant F64 :=
              (if Modified
               then (E * 1.32) / (W * 1.0e-3)
               else E / (W * 1.0e-3));
         begin
            return
              U.Build
                (P.Item,
                 [Real (-K / W), Real (Dcv), Real (K / E)],
                 V,
                 R,
                 (if Low (Mw)
                  then "mw"
                  elsif Low (Cv)
                  then "cv"
                  elsif Low (Eta)
                  then "eta"
                  else ""));
         end;
      end;
   end Eucken;

   function Eucken_Conductivity
     (Mw, Cv, Eta : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is (Eucken (Mw, Cv, Eta, R, False));

   function Eucken_Modified_Conductivity
     (Mw, Cv, Eta : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is (Eucken (Mw, Cv, Eta, R, True));
end Ricemath_Chem_Props.Transport;
