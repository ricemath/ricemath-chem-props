--  Caller-owned group contributions. No parameter table is included.
--  SPARK_Mode is Off: each arithmetic step rounds in the caller type.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Groups with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Contributions is array (Positive range <>) of Real;
   --  Sum counts[k]*values[k] in index order, in contribution units.
   --  Counts are unitless. Fractions and empty arrays are accepted.
   --  Invalid_Input: nonfinite or negative counts, then unequal values length,
   --  then nonfinite values. No_Value: nonfinite or nonzero subnormal sum.
   function Group_Sum (Counts, Values : Contributions) return Result;
end Ricemath_Chem_Props.Groups;
