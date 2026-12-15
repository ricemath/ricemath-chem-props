--  Ports of the libm functions that the Rust crate takes from the libm crate
--  (version 0.2.16). They give the same bits as the Rust functions. The Rust
--  code computes in f64, so the functions work on Long_Float; a Float is
--  widened first. SPARK_Mode is Off: the units have float arithmetic.
--  Licence: see the notice in the body.

package Ricemath_Chem_Props.Libm
  with SPARK_Mode => Off
is

   --  x * 2**n, exact unless the result overflows or underflows.
   function Scalbn (X : Long_Float; N : Integer) return Long_Float;

   --  Square root, correctly rounded (IEEE).
   function Sqrt (X : Long_Float) return Long_Float;

   --  e**x.
   function Exp (X : Long_Float) return Long_Float;

   --  Natural logarithm.
   function Log (X : Long_Float) return Long_Float;

   --  The IEEE bits of a value, and the value of IEEE bits.
   type Bits is mod 2**64;
   function To_Bits (X : Long_Float) return Bits;
   function From_Bits (B : Bits) return Long_Float;

end Ricemath_Chem_Props.Libm;
