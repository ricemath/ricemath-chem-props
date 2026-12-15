--  The helpers of the Rust trait Float: From_F64, To_F64, Epsilon, Mantissa_Digits.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Floats
  with SPARK_Mode => Off  --  float arithmetic
is

   --  The value nearest to V (round to nearest, ties to even).
   function From_F64 (V : Long_Float) return Real
   is (Real'Machine (Real (V)));

   --  The value as Long_Float (exact).
   function To_F64 (V : Real) return Long_Float
   is (Long_Float (V));

   --  The distance from 1 to the next larger value.
   Epsilon : constant Real := Real'Epsilon;

   --  The number of significand bits, the hidden bit included.
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

end Ricemath_Chem_Props.Floats;
