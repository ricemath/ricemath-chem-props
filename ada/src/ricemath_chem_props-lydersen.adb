--  SPARK_Mode is Off: correlations compute in Long_Float.

package body Ricemath_Chem_Props.Lydersen
  with SPARK_Mode => Off
is
   function Lydersen_Tc (Tb, Sum : Real) return Result is
      B : constant Numeric_Result := N.Check ("tb", Long_Float (Tb));
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
   begin
      return
        (if not B.Ok
         then N.Fail (B.Err)
         elsif not S.Ok
         then N.Fail (S.Err)
         else N.Finish (B.Item / ((0.567 + S.Item) - S.Item * S.Item)));
   end Lydersen_Tc;
   function Lydersen_Pc (Mw, Sum : Real) return Result is
      M : constant Numeric_Result := N.Check ("mw", Long_Float (Mw));
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
      D : Long_Float;
   begin
      D := 0.34 + S.Item;
      return
        (if not M.Ok
         then N.Fail (M.Err)
         elsif not S.Ok
         then N.Fail (S.Err)
         else N.Finish ((101_325.0 * M.Item) / (D * D)));
   end Lydersen_Pc;
   function Lydersen_Vc (Sum : Real) return Result is
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
   begin
      return
        (if not S.Ok
         then N.Fail (S.Err)
         else N.Finish ((40.0 + S.Item) * 1.0e-6));
   end Lydersen_Vc;
end Ricemath_Chem_Props.Lydersen;
