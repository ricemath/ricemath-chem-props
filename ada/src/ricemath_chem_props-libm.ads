--  Ports of functions of the Rust crate libm 0.2.16 (the version of Cargo.lock).
--  The Ada library gives other bits, so each function is ported.
--  exp is from FreeBSD e_exp.c. Copyright (C) 2004 by Sun Microsystems, Inc.
--  All rights reserved. Permission to use, copy, modify, and distribute this
--  software is freely granted, provided that this notice is preserved.
--  scalbn is from the libm crate (MIT licence).

with Interfaces;

package Ricemath_Chem_Props.Libm
  with SPARK_Mode => Off  --  float arithmetic
is

   function To_Bits (X : Long_Float) return Interfaces.Unsigned_64;

   function From_Bits (B : Interfaces.Unsigned_64) return Long_Float;

   --  x * 2**n, as libm scalbn.
   function Scalbn (X : Long_Float; N : Integer) return Long_Float;

   --  e**x, as libm exp.
   function Exp (X : Long_Float) return Long_Float;

end Ricemath_Chem_Props.Libm;
