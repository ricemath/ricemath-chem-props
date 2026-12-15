with Ada.Unchecked_Conversion;

package body Ricemath_Chem_Props.Libm
  with SPARK_Mode => Off  --  float arithmetic
is

   use type Interfaces.Unsigned_64;

   function Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function Real is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function To_Bits (X : Long_Float) return Interfaces.Unsigned_64
   is (Bits (X));

   function From_Bits (B : Interfaces.Unsigned_64) return Long_Float
   is (Real (B));

   --  The float 2**e for a biased exponent e.
   function Pow2_Biased (E : Integer) return Long_Float
   is (Real (Interfaces.Unsigned_64 (E) * 2**52));

   function Scalbn (X : Long_Float; N : Integer) return Long_Float is
      Exp_Max  : constant := 1023;
      Exp_Min  : constant := -1022;
      Add      : constant := 1022 - 53;
      Max_Pow  : constant Long_Float := Pow2_Biased (2046);
      Mul      : constant Long_Float := Pow2_Biased (1) * Pow2_Biased (1023 + 53);
      V        : Long_Float := X;
      K        : Integer := N;
   begin
      if K > Exp_Max then
         V := V * Max_Pow;
         K := K - Exp_Max;
         if K > Exp_Max then
            V := V * Max_Pow;
            K := K - Exp_Max;
            if K > Exp_Max then
               K := Exp_Max;
            end if;
         end if;
      elsif K < Exp_Min then
         V := V * Mul;
         K := K + Add;
         if K < Exp_Min then
            V := V * Mul;
            K := K + Add;
            if K < Exp_Min then
               K := Exp_Min;
            end if;
         end if;
      end if;
      return V * Pow2_Biased (1023 + K);
   end Scalbn;

   function Exp (X : Long_Float) return Long_Float is
      Half  : constant array (0 .. 1) of Long_Float := (0.5, -0.5);
      Ln2hi : constant Long_Float := 6.93147180369123816490e-01;
      Ln2lo : constant Long_Float := 1.90821492927058770002e-10;
      Invln2 : constant Long_Float := 1.44269504088896338700e+00;
      P1 : constant Long_Float := 1.66666666666666019037e-01;
      P2 : constant Long_Float := -2.77777777770155933842e-03;
      P3 : constant Long_Float := 6.61375632143793436117e-05;
      P4 : constant Long_Float := -1.65339022054652515390e-06;
      P5 : constant Long_Float := 4.13813679705723846039e-08;
      Big : constant Long_Float := Real (16#7fe0_0000_0000_0000#);

      V    : Long_Float := X;
      Hx   : Interfaces.Unsigned_64 := Bits (X) / 2**32;
      Sign : constant Natural := Natural (Hx / 2**31);
      Hi, Lo, C, Xx : Long_Float;
      K    : Integer;
   begin
      Hx := Hx mod 2**31;
      if Hx >= 16#4086_232b# then
         if X /= X then
            return X;
         end if;
         if X > 709.782712893383973096 then
            return X * Big;
         end if;
         if X < -745.13321910194110842 then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3fd6_2e42# then
         if Hx >= 16#3ff0_a2b2# then
            K := Integer (Long_Float'Truncation (Invln2 * V + Half (Sign)));
         else
            K := 1 - Sign - Sign;
         end if;
         Hi := V - Long_Float (K) * Ln2hi;
         Lo := Long_Float (K) * Ln2lo;
         V := Hi - Lo;
      elsif Hx > 16#3e30_0000# then
         K := 0;
         Hi := V;
         Lo := 0.0;
      else
         return 1.0 + V;
      end if;
      Xx := V * V;
      C := V - Xx * (P1 + Xx * (P2 + Xx * (P3 + Xx * (P4 + Xx * P5))));
      declare
         Y : constant Long_Float := 1.0 + (V * C / (2.0 - C) - Lo + Hi);
      begin
         return (if K = 0 then Y else Scalbn (Y, K));
      end;
   end Exp;

end Ricemath_Chem_Props.Libm;
