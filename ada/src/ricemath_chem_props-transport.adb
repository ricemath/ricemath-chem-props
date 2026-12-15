with Ada.Numerics.Generic_Elementary_Functions;
--  SPARK_Mode is Off: correlations use float arithmetic.

package body Ricemath_Chem_Props.Transport
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   type Inputs is array (Positive range <>) of Long_Float;
   function Formula (V : Inputs; Form : Positive) return Long_Float is
      A                                  : constant Long_Float := V (1);
      B                                  : constant Long_Float := V (2);
      C                                  : constant Long_Float := V (3);
      T                                  : constant Long_Float := V (V'Last);
      Tr, Tr2, E0, E1, Xi, Ts, Om, W, Wb : Long_Float;
      R                                  : constant Long_Float :=
        8.314_462_618_153_24;
   begin
      case Form is
         when 1      =>
            Tr := T / A;
            Tr2 := Tr * Tr;
            E0 := ((1.5174 - 2.135 * Tr) + 0.75 * Tr2) * 1.0e-5;
            E1 := ((4.2552 - 7.674 * Tr) + 3.4 * Tr2) * 1.0e-5;
            Xi :=
              ((2173.424 * N.Power (A, 1.0 / 6.0)) / Math.Sqrt (V (4)))
              / N.Power (B, 2.0 / 3.0);
            return (E0 + C * E1) / Xi;

         when 2      =>
            Ts := T / C;
            Om :=
              (1.16145
               * N.Power (Ts, -0.14874)
               + 0.52487 * N.Exponential (-0.77320 * Ts))
              + 2.16178 * N.Exponential (-2.43787 * Ts);
            return (2.669e-6 * Math.Sqrt (A * T)) / ((B * B) * Om);

         when 3      =>
            W := (A - T) / A;
            Wb := (A - B) / A;
            return
              ((1.11 / Math.Sqrt (C)) * (3.0 + 20.0 * N.Power (W, 2.0 / 3.0)))
              / (3.0 + 20.0 * N.Power (Wb, 2.0 / 3.0));

         when 4      =>
            return (C * (B + 2.25 * R)) / (A * 1.0e-3);

         when others =>
            return (C * (1.32 * B + 1.77 * R)) / (A * 1.0e-3);
      end case;
   end Formula;
   function Evaluate (V : Inputs; Form : Positive) return Result is
      function Name (I : Positive) return String
      is (if Form = 1
          then
            (case I is
               when 1      => "tc",
               when 2      => "pc",
               when 3      => "omega",
               when 4      => "mw",
               when others => "t")
          elsif Form = 2
          then
            (case I is
               when 1      => "mw",
               when 2      => "sigma",
               when 3      => "eps_k",
               when others => "t")
          elsif Form = 3
          then
            (case I is
               when 1      => "tc",
               when 2      => "tb",
               when 3      => "mw",
               when others => "t")
          else
            (case I is
               when 1      => "mw",
               when 2      => "cv",
               when others => "eta"));
   begin
      for I in V'Range loop
         declare
            Key : constant String := Name (I);
            R   : constant Numeric_Result :=
              N.Check
                (Key,
                 V (I),
                 Key /= "omega",
                 (if Form = 3 and I = 4 then V (1) else Long_Float'Last));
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
   function F (X : Real) return Long_Float
   is (Long_Float (X));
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
