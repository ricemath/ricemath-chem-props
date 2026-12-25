with Ada.Numerics.Generic_Elementary_Functions;

--  SPARK_Mode is Off: the rules use float arithmetic.

package body Ricemath_Chem_Props.Mixture
  with SPARK_Mode => Off
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   function F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Non_Negative (X : Long_Float) return Boolean
   is (X >= 0.0 and then X <= Long_Float'Last);

   function Kay
     (X, V : Vector; Name : String; Positive : Boolean) return Result
   is
      Sum : Long_Float := 0.0;
      Y   : Long_Float := 0.0;
   begin
      if X'Length = 0 or else X'Length /= V'Length then
         return
           N.Fail
             (Invalid
                ("x", "must be non-empty and as long as the property slice"));
      end if;
      for Item of X loop
         if not Non_Negative (F64 (Item)) then
            return N.Fail (Invalid ("x", "must be finite and at least 0"));
         end if;
         Sum := Sum + F64 (Item);
      end loop;
      if abs (Sum - 1.0) > 1.0e-9 then
         return N.Fail (Invalid ("x", "must sum to 1"));
      end if;
      for I in X'Range loop
         declare
            Value : constant Long_Float := F64 (V (V'First + I - X'First));
            Check : constant Numeric_Result := N.Check (Name, Value, Positive);
         begin
            if not Check.Ok then
               return N.Fail (Check.Err);
            end if;
            Y := Y + F64 (X (I)) * Value;
         end;
      end loop;
      return N.Finish (Y, False);
   end Kay;

   function Kay_Tc (X, Tc : Vector) return Result
   is (Kay (X, Tc, "tc", True));
   function Kay_Pc (X, Pc : Vector) return Result
   is (Kay (X, Pc, "pc", True));
   function Kay_Omega (X, Omega : Vector) return Result
   is (Kay (X, Omega, "omega", False));

   function Lorentz_Sigma (Sigma_I, Sigma_J : Real) return Result is
      A : constant Long_Float := F64 (Sigma_I);
      B : constant Long_Float := F64 (Sigma_J);
   begin
      declare
         R : constant Numeric_Result := N.Check ("sigma_i", A);
      begin
         if not R.Ok then
            return N.Fail (R.Err);
         end if;
      end;
      declare
         R : constant Numeric_Result := N.Check ("sigma_j", B);
      begin
         if not R.Ok then
            return N.Fail (R.Err);
         end if;
      end;
      return N.Finish (A + (B - A) / 2.0, False);
   end Lorentz_Sigma;

   function Berthelot_Epsilon (Eps_I, Eps_J, K_Ij : Real) return Result is
      A : constant Long_Float := F64 (Eps_I);
      B : constant Long_Float := F64 (Eps_J);
      K : constant Long_Float := F64 (K_Ij);
   begin
      if not Non_Negative (A) then
         return N.Fail (Invalid ("eps_i", "must be finite and at least 0"));
      elsif not Non_Negative (B) then
         return N.Fail (Invalid ("eps_j", "must be finite and at least 0"));
      end if;
      declare
         R : constant Numeric_Result := N.Check ("k_ij", K, False);
      begin
         if not R.Ok then
            return N.Fail (R.Err);
         end if;
      end;
      if K >= 1.0 then
         return N.Fail (Invalid ("k_ij", "must be less than 1"));
      end if;
      return N.Finish ((1.0 - K) * Math.Sqrt (A * B), False);
   end Berthelot_Epsilon;

   function Lorentz_Sigma
     (Sigma_I, Sigma_J : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Sigma_I, Sigma_J];
   begin
      U.Check (V, R);
      declare
         P : constant Result := Lorentz_Sigma (Sigma_I.Value, Sigma_J.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         return
           U.Build
             (P.Item,
              [0.5, 0.5],
              V,
              R,
              (if U.Below (F64 (Sigma_I.Value), F64 (Sigma_I.Std_Dev), 0.0)
               then "sigma_i"
               elsif U.Below (F64 (Sigma_J.Value), F64 (Sigma_J.Std_Dev), 0.0)
               then "sigma_j"
               else ""));
      end;
   end Lorentz_Sigma;

   function Berthelot_Epsilon
     (Eps_I, Eps_J, K_Ij : U.Measured; R : U.Matrix_Access := null)
      return U.Propagated
   is
      V : constant U.Measured_Array := [Eps_I, Eps_J, K_Ij];
   begin
      U.Check (V, R);
      declare
         P : constant Result :=
           Berthelot_Epsilon (Eps_I.Value, Eps_J.Value, K_Ij.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            A : constant Long_Float := F64 (Eps_I.Value);
            B : constant Long_Float := F64 (Eps_J.Value);
            K : constant Long_Float := F64 (K_Ij.Value);
            C : constant Long_Float := 1.0 - K;
         begin
            return
              U.Build
                (P.Item,
                 [Real (C * 0.5 * Math.Sqrt (B / A)),
                  Real (C * 0.5 * Math.Sqrt (A / B)),
                  Real (-Math.Sqrt (A * B))],
                 V,
                 R,
                 (if U.Below (A, F64 (Eps_I.Std_Dev), 0.0)
                  then "eps_i"
                  elsif U.Below (B, F64 (Eps_J.Std_Dev), 0.0)
                  then "eps_j"
                  elsif K + 2.0 * F64 (K_Ij.Std_Dev) > 1.0
                  then "k_ij"
                  else ""));
         end;
      end;
   end Berthelot_Epsilon;
end Ricemath_Chem_Props.Mixture;
