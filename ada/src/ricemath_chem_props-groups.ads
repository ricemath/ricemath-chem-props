--  SPARK_Mode is Off: each arithmetic step rounds in the caller type.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Groups with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Contributions is array (Positive range <>) of Real;
   --  Sum counts[k]*values[k] in order, in contribution units; empty arrays give 0.
   --  Invalid_Input: nonfinite/negative counts, unequal length, nonfinite values, in order.
   --  Counts are unitless; fractions accepted. No_Value: nonfinite/nonzero subnormal sum.
   function Group_Sum (Counts, Values : Contributions) return Result;
end Ricemath_Chem_Props.Groups;
