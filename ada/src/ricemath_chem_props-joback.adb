--  SPARK_Mode is Off: correlations compute in Long_Float.

package body Ricemath_Chem_Props.Joback
  with SPARK_Mode => Off
is
   function Affine
     (Sum : Real; Offset, Scale : Long_Float; Positive : Boolean := True)
      return Result
   is
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
   begin
      if not S.Ok then
         return N.Fail (S.Err);
      end if;
      return N.Finish ((Offset + S.Item) * Scale, Positive);
   end Affine;
   function Joback_Tb (Sum : Real) return Result
   is (Affine (Sum, 198.0, 1.0));
   function Joback_Tm (Sum : Real) return Result
   is (Affine (Sum, 122.5, 1.0));
   function Joback_Vc (Sum : Real) return Result
   is (Affine (Sum, 17.5, 1.0e-6));
   function Joback_Hf (Sum : Real) return Result
   is (Affine (Sum, 68.29, 1.0e3, False));
   function Joback_Gf (Sum : Real) return Result
   is (Affine (Sum, 53.88, 1.0e3, False));
   function Joback_Hvap (Sum : Real) return Result
   is (Affine (Sum, 15.30, 1.0e3));
   function Joback_Hfus (Sum : Real) return Result
   is (Affine (Sum, -0.88, 1.0e3, False));
   function Joback_Tc (Tb, Sum : Real) return Result is
      B : constant Numeric_Result := N.Check ("tb", Long_Float (Tb));
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
   begin
      if not B.Ok then
         return N.Fail (B.Err);
      elsif not S.Ok then
         return N.Fail (S.Err);
      end if;
      return N.Finish (B.Item / ((0.584 + 0.965 * S.Item) - S.Item * S.Item));
   end Joback_Tc;
   function Joback_Pc (Atoms, Sum : Real) return Result is
      A : constant Numeric_Result := N.Check ("atoms", Long_Float (Atoms));
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
      D : Long_Float;
   begin
      if not A.Ok then
         return N.Fail (A.Err);
      elsif not S.Ok then
         return N.Fail (S.Err);
      end if;
      D := (0.113 + 0.0032 * A.Item) - S.Item;
      return N.Finish (1.0e5 / (D * D));
   end Joback_Pc;
   type Wide_Sums is array (Positive range <>) of Long_Float;
   function Inputs (Sums : Wide_Sums; T : Real) return Numeric_Result is
   begin
      for S of Sums loop
         declare
            C : constant Numeric_Result := N.Check ("sums", S, False);
         begin
            if not C.Ok then
               return C;
            end if;
         end;
      end loop;
      return N.Check ("t", Long_Float (T));
   end Inputs;
   function Joback_Cp (Sums : Heat_Sums; T : Real) return Result is
      C              : constant Numeric_Result :=
        Inputs ([for S of Sums => Long_Float (S)], T);
      A0, A1, A2, A3 : Long_Float;
   begin
      if not C.Ok then
         return N.Fail (C.Err);
      end if;
      A0 := Long_Float (Sums (1)) - 37.93;
      A1 := Long_Float (Sums (2)) + 0.210;
      A2 := Long_Float (Sums (3)) - 3.91e-4;
      A3 := Long_Float (Sums (4)) + 2.06e-7;
      return
        N.Finish (A0 + C.Item * (A1 + C.Item * (A2 + C.Item * A3)), False);
   end Joback_Cp;
   function Joback_Viscosity
     (Mw : Real; Sums : Viscosity_Sums; T : Real) return Result
   is
      M : constant Numeric_Result := N.Check ("mw", Long_Float (Mw));
   begin
      if not M.Ok then
         return N.Fail (M.Err);
      end if;
      declare
         C : constant Numeric_Result :=
           Inputs ([for S of Sums => Long_Float (S)], T);
      begin
         if not C.Ok then
            return N.Fail (C.Err);
         end if;
         return
           N.Finish
             (M.Item
              * N.Exponential
                  (((Long_Float (Sums (1)) - 597.82)
                    / C.Item
                    + Long_Float (Sums (2)))
                   - 11.202));
      end;
   end Joback_Viscosity;
end Ricemath_Chem_Props.Joback;
