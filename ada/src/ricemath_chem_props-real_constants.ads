--  SPARK_Mode is Off: the unit has float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Real_Constants with SPARK_Mode => Off is

   --  The Rust constant is an f64. It is built from a Long_Float constant.
   Gas_Constant_64 : constant Long_Float := 8.314_462_618_153_24;

   Gas_Constant : constant Real := Real (Gas_Constant_64);

end Ricemath_Chem_Props.Real_Constants;
