--  SPARK_Mode is Off: correlations compute in Long_Float.

package body Ricemath_Chem_Props.Lydersen
  with SPARK_Mode => Off
is
   function Lydersen_Tc (Tb, Sum : Real) return Result is
      B : constant Numeric_Result := N.Check ("tb", Long_Float (Tb));
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
   begin
      if not B.Ok then
         return N.Fail (B.Err);
      elsif not S.Ok then
         return N.Fail (S.Err);
      end if;
      return N.Finish (B.Item / ((0.567 + S.Item) - S.Item * S.Item));
   end Lydersen_Tc;
   function Lydersen_Pc (Mw, Sum : Real) return Result is
      M : constant Numeric_Result := N.Check ("mw", Long_Float (Mw));
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
      D : Long_Float;
   begin
      if not M.Ok then
         return N.Fail (M.Err);
      elsif not S.Ok then
         return N.Fail (S.Err);
      end if;
      D := 0.34 + S.Item;
      return N.Finish ((101_325.0 * M.Item) / (D * D));
   end Lydersen_Pc;
   function Lydersen_Vc (Sum : Real) return Result is
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
   begin
      if not S.Ok then
         return N.Fail (S.Err);
      end if;
      return N.Finish ((40.0 + S.Item) * 1.0e-6);
   end Lydersen_Vc;
end Ricemath_Chem_Props.Lydersen;
