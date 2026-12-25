package body Ricemath_Chem_Props.Lydersen is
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

   function F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Lydersen_Tc
     (Tb, Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      V : constant U.Measured_Array := [Tb, Sum];
   begin
      U.Check (V, R);
      declare
         P : constant Result := Lydersen_Tc (Tb.Value, Sum.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            S    : constant Long_Float := F64 (Sum.Value);
            Q    : constant Long_Float := (0.567 + S) - S * S;
            Lo   : constant Long_Float := S - 2.0 * F64 (Sum.Std_Dev);
            Hi   : constant Long_Float := S + 2.0 * F64 (Sum.Std_Dev);
            Pole : constant Boolean :=
              (0.567 + Lo) - Lo * Lo <= 0.0
              or else (0.567 + Hi) - Hi * Hi <= 0.0;
         begin
            return
              U.Build
                (P.Item,
                 [Real (1.0 / Q),
                  Real (-F64 (Tb.Value) * (1.0 - 2.0 * S) / (Q * Q))],
                 V,
                 R,
                 (if U.Below (F64 (Tb.Value), F64 (Tb.Std_Dev), 0.0)
                  then "tb"
                  else ""),
                 (if Pole
                  then "sum is within 2 std_dev of a zero of the denominator"
                  else ""));
         end;
      end;
   end Lydersen_Tc;
end Ricemath_Chem_Props.Lydersen;
