with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Characters.Handling;
--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Transport
  with SPARK_Mode => Off
is
   subtype F64 is Long_Float;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (F64);
   type Inputs is array (Positive range <>) of F64;
   function Formula (V : Inputs; Form : Positive) return F64 is
      A : constant F64 := V (1);
      B : constant F64 := V (2);
      C : constant F64 := V (3);
      T : constant F64 := V (V'Last);
      R : constant F64 := 8.314_462_618_153_24;
      function Ls return F64 is
         Tr  : constant F64 := T / A;
         Tr2 : constant F64 := Tr * Tr;
         E0  : constant F64 := ((1.5174 - 2.135 * Tr) + 0.75 * Tr2) * 1.0e-5;
         E1  : constant F64 := ((4.2552 - 7.674 * Tr) + 3.4 * Tr2) * 1.0e-5;
         Xi  : constant F64 :=
           ((2173.424 * N.Power (A, 1.0 / 6.0)) / Math.Sqrt (V (4)))
           / N.Power (B, 2.0 / 3.0);
      begin
         return (E0 + C * E1) / Xi;
      end Ls;
      function Ce return F64 is
         Ts : constant F64 := T / C;
         Om : constant F64 :=
           (1.16145
            * N.Power (Ts, -0.14874)
            + 0.52487 * N.Exponential (-0.77320 * Ts))
           + 2.16178 * N.Exponential (-2.43787 * Ts);
      begin
         return (2.669e-6 * Math.Sqrt (A * T)) / ((B * B) * Om);
      end Ce;
   begin
      return
        (case Form is
           when 1      => Ls,
           when 2      => Ce,
           when 3      =>
             ((1.11 / Math.Sqrt (C))
              * (3.0 + 20.0 * N.Power ((A - T) / A, 2.0 / 3.0)))
             / (3.0 + 20.0 * N.Power ((A - B) / A, 2.0 / 3.0)),
           when 4      => (C * (B + 2.25 * R)) / (A * 1.0e-3),
           when others => (C * (1.32 * B + 1.77 * R)) / (A * 1.0e-3));
   end Formula;
   function Evaluate (V : Inputs; Form : Positive) return Result is
      type Key is (tc, pc, omega, mw, t, sigma, eps_k, tb, cv, eta);
      type Keys is array (1 .. 5) of Key;
      type Key_Table is array (1 .. 5) of Keys;
      Names : constant Key_Table :=
        [[tc, pc, omega, mw, t],
         [mw, sigma, eps_k, t, t],
         [tc, tb, mw, t, t],
         [mw, cv, eta, eta, eta],
         [mw, cv, eta, eta, eta]];
   begin
      for I in V'Range loop
         declare
            Key : constant String :=
              Ada.Characters.Handling.To_Lower (Names (Form) (I)'Image);
            R   : constant Numeric_Result :=
              N.Check
                (Key,
                 V (I),
                 Key /= "omega",
                 (if Form = 3 and I = 4 then V (1) else F64'Last));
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
      return N.Finish (Formula (V, Form));
   end Evaluate;
   function F (X : Real) return F64
   is (F64 (X));
   function Letsou_Stiel_Viscosity (Tc, Pc, Omega, Mw, T : Real) return Result
   is (Evaluate ([F (Tc), F (Pc), F (Omega), F (Mw), F (T)], 1));
   function Chapman_Enskog_Viscosity (Mw, Sigma, Eps_K, T : Real) return Result
   is (Evaluate ([F (Mw), F (Sigma), F (Eps_K), F (T)], 2));
   function Sato_Riedel_Conductivity (Tc, Tb, Mw, T : Real) return Result
   is (Evaluate ([F (Tc), F (Tb), F (Mw), F (T)], 3));
   function Eucken_Conductivity (Mw, Cv, Eta : Real) return Result
   is (Evaluate ([F (Mw), F (Cv), F (Eta)], 4));
   function Eucken_Modified_Conductivity (Mw, Cv, Eta : Real) return Result
   is (Evaluate ([F (Mw), F (Cv), F (Eta)], 5));
end Ricemath_Chem_Props.Transport;
