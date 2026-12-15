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
          ((case Form is
              when 1      => Ls,
              when 2      => Ce,
              when 3      =>
                ((1.11 / Math.Sqrt (C))
                 * (3.0 + 20.0 * Pow ((A - Temp) / A, 2.0 / 3.0)))
                / (3.0 + 20.0 * Pow ((A - B) / A, 2.0 / 3.0)),
              when 4      => (C * (B + 2.25 * R)) / (A * 1.0e-3),
              when others => (C * (1.32 * B + 1.77 * R)) / (A * 1.0e-3)));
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
end Ricemath_Chem_Props.Transport;
