--  Licence notice. exp and log are ports of the FreeBSD msun files e_exp.c and
--  e_log.c, through the Rust libm crate 0.2.16 (MIT). The original notice:
--  Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
--  Permission to use, copy, modify, and distribute this software is freely
--  granted, provided that this notice is preserved.
--  scalbn follows the generic scalbn of the libm crate (MIT).

with Ada.Unchecked_Conversion;

package body Ricemath_Chem_Props.Libm
  with SPARK_Mode => Off
is

   type Word is mod 2**32;

   function To_Bits (X : Long_Float) return Bits is
      function Convert is new Ada.Unchecked_Conversion (Long_Float, Bits);
   begin
      return Convert (X);
   end To_Bits;

   function From_Bits (B : Bits) return Long_Float is
      function Convert is new Ada.Unchecked_Conversion (Bits, Long_Float);
   begin
      return Convert (B);
   end From_Bits;

   function High_Word (X : Long_Float) return Word
   is (Word (To_Bits (X) / 2**32));

   --  A runtime zero: it stops the compiler from folding 0.0 divisions.
   Zero : constant Long_Float := Long_Float'Value ("0.0");

   function Is_Nan (X : Long_Float) return Boolean
   is (X /= X);

   function Scalbn (X : Long_Float; N : Integer) return Long_Float is
      Exp_Max       : constant := 1023;
      Exp_Min       : constant := -1022;
      F_Exp_Max     : constant Long_Float :=
        From_Bits (16#7FE0_0000_0000_0000#);
      F_Exp_Min     : constant Long_Float :=
        From_Bits (16#0010_0000_0000_0000#);
      F_Pow_Subnorm : constant Long_Float :=
        From_Bits (16#4340_0000_0000_0000#);
      V             : Long_Float := X;
      K             : Integer := N;
   begin
      if K > Exp_Max then
         V := V * F_Exp_Max;
         K := K - Exp_Max;
         if K > Exp_Max then
            V := V * F_Exp_Max;
            K := K - Exp_Max;
            if K > Exp_Max then
               K := Exp_Max;
            end if;
         end if;
      elsif K < Exp_Min then
         declare
            Mul : constant Long_Float := F_Exp_Min * F_Pow_Subnorm;
            Add : constant Integer := -Exp_Min - 53;
         begin
            V := V * Mul;
            K := K + Add;
            if K < Exp_Min then
               V := V * Mul;
               K := K + Add;
               if K < Exp_Min then
                  K := Exp_Min;
               end if;
            end if;
         end;
      end if;
      return V * From_Bits (Bits (1023 + K) * 2**52);
   end Scalbn;

   function Sqrt (X : Long_Float) return Long_Float is
      function Root (Y : Long_Float) return Long_Float
      with Import, Convention => Intrinsic, External_Name => "__builtin_sqrt";
   begin
      return Root (X);
   end Sqrt;

   function Exp (X : Long_Float) return Long_Float is
      Half             : constant array (0 .. 1) of Long_Float := [0.5, -0.5];
      Ln2hi            : constant Long_Float := 6.93147180369123816490e-01;
      Ln2lo            : constant Long_Float := 1.90821492927058770002e-10;
      Invln2           : constant Long_Float := 1.44269504088896338700e+00;
      P1               : constant Long_Float := 1.66666666666666019037e-01;
      P2               : constant Long_Float := -2.77777777770155933842e-03;
      P3               : constant Long_Float := 6.61375632143793436117e-05;
      P4               : constant Long_Float := -1.65339022054652515390e-06;
      P5               : constant Long_Float := 4.13813679705723846039e-08;
      X1p1023          : constant Long_Float :=
        From_Bits (16#7FE0_0000_0000_0000#);
      V                : Long_Float := X;
      Hx               : Word := High_Word (X);
      Sign             : constant Natural := Natural (Hx / 2**31);
      Hi, Lo, C, Xx, Y : Long_Float;
      K                : Integer;
   begin
      Hx := Hx and 16#7FFF_FFFF#;
      if Hx >= 16#4086_232B# then
         if Is_Nan (X) then
            return X;
         end if;
         if X > 709.782712893383973096 then
            return V * X1p1023;
         end if;
         if X < -745.13321910194110842 then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3FD6_2E42# then
         if Hx >= 16#3FF0_A2B2# then
            K := Integer (Long_Float'Truncation (Invln2 * V + Half (Sign)));
         else
            K := 1 - Sign - Sign;
         end if;
         Hi := V - Long_Float (K) * Ln2hi;
         Lo := Long_Float (K) * Ln2lo;
         V := Hi - Lo;
      elsif Hx > 16#3E30_0000# then
         K := 0;
         Hi := V;
         Lo := 0.0;
      else
         return 1.0 + V;
      end if;
      Xx := V * V;
      C := V - Xx * (P1 + Xx * (P2 + Xx * (P3 + Xx * (P4 + Xx * P5))));
      Y := 1.0 + (V * C / (2.0 - C) - Lo + Hi);
      return (if K = 0 then Y else Scalbn (Y, K));
   end Exp;

   function Log (X : Long_Float) return Long_Float is
      Ln2_Hi                          : constant Long_Float :=
        6.93147180369123816490e-01;
      Ln2_Lo                          : constant Long_Float :=
        1.90821492927058770002e-10;
      Lg1                             : constant Long_Float :=
        6.666666666666735130e-01;
      Lg2                             : constant Long_Float :=
        3.999999999940941908e-01;
      Lg3                             : constant Long_Float :=
        2.857142874366239149e-01;
      Lg4                             : constant Long_Float :=
        2.222219843214978396e-01;
      Lg5                             : constant Long_Float :=
        1.818357216161805012e-01;
      Lg6                             : constant Long_Float :=
        1.531383769920937332e-01;
      Lg7                             : constant Long_Float :=
        1.479819860511658591e-01;
      X1p54                           : constant Long_Float :=
        From_Bits (16#4350_0000_0000_0000#);
      V                               : Long_Float := X;
      Ui                              : Bits := To_Bits (X);
      Hx                              : Word := Word (Ui / 2**32);
      K                               : Integer := 0;
      F, Hfsq, S, Z, W, T1, T2, R, Dk : Long_Float;
   begin
      if Hx < 16#0010_0000# or else Hx >= 2**31 then
         if (Ui * 2) = 0 then
            return -1.0 / (V * V);
         end if;
         if Hx >= 2**31 then
            return (V - V) / Zero;
         end if;
         K := K - 54;
         V := V * X1p54;
         Ui := To_Bits (V);
         Hx := Word (Ui / 2**32);
      elsif Hx >= 16#7FF0_0000# then
         return V;
      elsif Hx = 16#3FF0_0000# and then Ui mod 2**32 = 0 then
         return 0.0;
      end if;
      Hx := Hx + (16#3FF0_0000# - 16#3FE6_A09E#);
      K := K + Integer (Hx / 2**20) - 16#3FF#;
      Hx := (Hx and 16#000F_FFFF#) + 16#3FE6_A09E#;
      Ui := Bits (Hx) * 2**32 + (Ui mod 2**32);
      V := From_Bits (Ui);
      F := V - 1.0;
      Hfsq := 0.5 * F * F;
      S := F / (2.0 + F);
      Z := S * S;
      W := Z * Z;
      T1 := W * (Lg2 + W * (Lg4 + W * Lg6));
      T2 := Z * (Lg1 + W * (Lg3 + W * (Lg5 + W * Lg7)));
      R := T2 + T1;
      Dk := Long_Float (K);
      return S * (Hfsq + R) + Dk * Ln2_Lo - Hfsq + F + Dk * Ln2_Hi;
   end Log;

end Ricemath_Chem_Props.Libm;
