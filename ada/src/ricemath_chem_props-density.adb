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
      function Name (I : Positive) return String is
      begin
         if I = 1 then
            return "tc";
         elsif I = V'Last then
            return "t";
         elsif Form = 1 then
            return (if I = 2 then "pc" else "zra");
         elsif Form = 2 then
            return (if I = 2 then "zra" elsif I = 3 then "t_ref" else "v_ref");
         else
            return (if I = 2 then "v_star" else "omega");
         end if;
      end Name;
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
      Tr := T / A;
      if Tr < 0.25 or Tr > 0.95 then
         return N.Fail (Invalid ("t", "t / tc must be in [0.25, 0.95]"));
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
   function Rackett_Volume (Tc, Pc, Zra, T : Real) return Result
   is (Evaluate
         ([Long_Float (Tc), Long_Float (Pc), Long_Float (Zra), Long_Float (T)],
          1));
   function Rackett_Volume_Ref (Tc, Zra, T_Ref, V_Ref, T : Real) return Result
   is (Evaluate
         ([Long_Float (Tc),
           Long_Float (Zra),
           Long_Float (T_Ref),
           Long_Float (V_Ref),
           Long_Float (T)],
          2));
   function Costald_Volume (Tc, V_Star, Omega, T : Real) return Result
   is (Evaluate
         ([Long_Float (Tc),
           Long_Float (V_Star),
           Long_Float (Omega),
           Long_Float (T)],
          3));
end Ricemath_Chem_Props.Density;
