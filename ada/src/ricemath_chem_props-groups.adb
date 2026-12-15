--  SPARK_Mode is Off: products and additions round in Real.

package body Ricemath_Chem_Props.Groups
  with SPARK_Mode => Off
is
   function Group_Sum (Counts, Values : Contributions) return Result is
      Acc     : Real := 0.0;
      Product : Real;
      Offset  : Natural := 0;
   begin
      for Count of Counts loop
         if not (Count >= 0.0 and Count <= Real'Last) then
            return
              N.Fail (Invalid ("counts", "must be finite and at least 0"));
         end if;
      end loop;
      if Values'Length /= Counts'Length then
         return N.Fail (Invalid ("values", "must have the length of counts"));
      end if;
      for V of Values loop
         if not (V >= -Real'Last and V <= Real'Last) then
            return N.Fail (Invalid ("values", "must be finite"));
         end if;
         Product := Real'Machine (Counts (Counts'First + Offset) * V);
         Acc := Real'Machine (Acc + Product);
         Offset := Offset + 1;
      end loop;
      return N.Finish (Long_Float (Acc), False);
   end Group_Sum;
end Ricemath_Chem_Props.Groups;
