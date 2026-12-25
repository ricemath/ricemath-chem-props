package body Ricemath_Chem_Props.Joback is
   function Affine
     (Sum : Real; Offset, Scale : Long_Float; Positive : Boolean := True)
      return Result
   is
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
   begin
      if not S.Ok then
         return N.Fail (S.Err);
      end if;
      return N.Finish ((Offset + S.Item) * Scale, Positive);
   end Affine;
   function Joback_Tb (Sum : Real) return Result
   is (Affine (Sum, 198.0, 1.0));
   function Joback_Tm (Sum : Real) return Result
   is (Affine (Sum, 122.5, 1.0));
   function Joback_Vc (Sum : Real) return Result
   is (Affine (Sum, 17.5, 1.0e-6));
   function Joback_Hf (Sum : Real) return Result
   is (Affine (Sum, 68.29, 1.0e3, False));
   function Joback_Gf (Sum : Real) return Result
   is (Affine (Sum, 53.88, 1.0e3, False));
   function Joback_Hvap (Sum : Real) return Result
   is (Affine (Sum, 15.30, 1.0e3));
   function Joback_Hfus (Sum : Real) return Result
   is (Affine (Sum, -0.88, 1.0e3, False));
   function Joback_Tc (Tb, Sum : Real) return Result is
      B : constant Numeric_Result := N.Check ("tb", Long_Float (Tb));
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
   begin
      if not B.Ok then
         return N.Fail (B.Err);
      elsif not S.Ok then
         return N.Fail (S.Err);
      end if;
      return N.Finish (B.Item / ((0.584 + 0.965 * S.Item) - S.Item * S.Item));
   end Joback_Tc;
   function Joback_Pc (Atoms, Sum : Real) return Result is
      A : constant Numeric_Result := N.Check ("atoms", Long_Float (Atoms));
      S : constant Numeric_Result := N.Check ("sum", Long_Float (Sum), False);
      D : Long_Float;
   begin
      if not A.Ok then
         return N.Fail (A.Err);
      elsif not S.Ok then
         return N.Fail (S.Err);
      end if;
      D := (0.113 + 0.0032 * A.Item) - S.Item;
      return N.Finish (1.0e5 / (D * D));
   end Joback_Pc;
   type Wide_Sums is array (Positive range <>) of Long_Float;
   function Inputs (Sums : Wide_Sums; T : Real) return Numeric_Result is
   begin
      for S of Sums loop
         if not (S >= -Long_Float'Last and S <= Long_Float'Last) then
            return N.Check ("sums", S, False);
         end if;
      end loop;
      return N.Check ("t", Long_Float (T));
   end Inputs;
   function Joback_Cp (Sums : Heat_Sums; T : Real) return Result is
      C              : constant Numeric_Result :=
        Inputs ([for S of Sums => Long_Float (S)], T);
      A0, A1, A2, A3 : Long_Float;
   begin
      if not C.Ok then
         return N.Fail (C.Err);
      end if;
      A0 := Long_Float (Sums (1)) - 37.93;
      A1 := Long_Float (Sums (2)) + 0.210;
      A2 := Long_Float (Sums (3)) - 3.91e-4;
      A3 := Long_Float (Sums (4)) + 2.06e-7;
      return
        N.Finish (A0 + C.Item * (A1 + C.Item * (A2 + C.Item * A3)), False);
   end Joback_Cp;
   function Joback_Viscosity
     (Mw : Real; Sums : Viscosity_Sums; T : Real) return Result
   is
      M : constant Numeric_Result := N.Check ("mw", Long_Float (Mw));
      C : constant Numeric_Result :=
        Inputs ([for S of Sums => Long_Float (S)], T);
      E : Long_Float;
   begin
      if not M.Ok then
         return N.Fail (M.Err);
      elsif not C.Ok then
         return N.Fail (C.Err);
      end if;
      E :=
        ((Long_Float (Sums (1)) - 597.82) / C.Item + Long_Float (Sums (2)))
        - 11.202;
      return N.Finish (M.Item * N.Exponential (E));
   end Joback_Viscosity;

   function F64 (X : Real) return Long_Float
   is (Long_Float (X));

   --  One sum input with a constant slope.
   function Sum_Form
     (P     : Result;
      Sum   : U.Measured;
      R     : U.Matrix_Access;
      Slope : Long_Float;
      Low   : Long_Float) return U.Propagated
   is
      V : constant U.Measured_Array := [1 => Sum];
   begin
      U.Check (V, R);
      if not P.Ok then
         raise U.Uncertain_Error with Message (P.Err);
      end if;
      return
        U.Build
          (P.Item,
           [1 => Real (Slope)],
           V,
           R,
           (if U.Below (F64 (Sum.Value), F64 (Sum.Std_Dev), Low)
            then "sum"
            else ""));
   end Sum_Form;

   function Joback_Tb
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is (Sum_Form (Joback_Tb (Sum.Value), Sum, R, 1.0, -198.0));

   function Joback_Tm
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is (Sum_Form (Joback_Tm (Sum.Value), Sum, R, 1.0, -122.5));

   function Joback_Vc
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is (Sum_Form (Joback_Vc (Sum.Value), Sum, R, 1.0e-6, -17.5));

   function Joback_Hf
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is (Sum_Form (Joback_Hf (Sum.Value), Sum, R, 1.0e3, Long_Float'First));

   function Joback_Gf
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is (Sum_Form (Joback_Gf (Sum.Value), Sum, R, 1.0e3, Long_Float'First));

   function Joback_Hvap
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is (Sum_Form (Joback_Hvap (Sum.Value), Sum, R, 1.0e3, -15.30));

   function Joback_Hfus
     (Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is (Sum_Form (Joback_Hfus (Sum.Value), Sum, R, 1.0e3, Long_Float'First));

   function Joback_Tc
     (Tb, Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      V : constant U.Measured_Array := [Tb, Sum];
   begin
      U.Check (V, R);
      declare
         P : constant Result := Joback_Tc (Tb.Value, Sum.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            Q    : constant Long_Float :=
              (0.584 + 0.965 * F64 (Sum.Value)) - F64 (Sum.Value)**2;
            Lo   : constant Long_Float :=
              F64 (Sum.Value) - 2.0 * F64 (Sum.Std_Dev);
            Hi   : constant Long_Float :=
              F64 (Sum.Value) + 2.0 * F64 (Sum.Std_Dev);
            Pole : constant Boolean :=
              (0.584 + 0.965 * Lo) - Lo * Lo <= 0.0
              or else (0.584 + 0.965 * Hi) - Hi * Hi <= 0.0;
         begin
            return
              U.Build
                (P.Item,
                 [Real (1.0 / Q),
                  Real
                    (-F64 (Tb.Value)
                     * (0.965 - 2.0 * F64 (Sum.Value))
                     / (Q * Q))],
                 V,
                 R,
                 (if U.Below (F64 (Tb.Value), F64 (Tb.Std_Dev), 0.0)
                  then "tb"
                  else ""),
                 (if Pole
                  then "sum is within 2 std_dev of a zero of the denominator"
                  else ""));
         end;
      end;
   end Joback_Tc;

   function Joback_Pc
     (Atoms, Sum : U.Measured; R : U.Matrix_Access := null) return U.Propagated
   is
      V : constant U.Measured_Array := [Atoms, Sum];
   begin
      U.Check (V, R);
      declare
         P : constant Result := Joback_Pc (Atoms.Value, Sum.Value);
      begin
         if not P.Ok then
            raise U.Uncertain_Error with Message (P.Err);
         end if;
         declare
            D  : constant Long_Float :=
              (0.113 + 0.0032 * F64 (Atoms.Value)) - F64 (Sum.Value);
            K  : constant Long_Float := -2.0e5 / (D * D * D);
            Sd : constant Long_Float :=
              U.Linear_Std_Dev ([0.0032, -1.0], V, R);
         begin
            return
              U.Build
                (P.Item,
                 [Real (K * 0.0032), Real (-K)],
                 V,
                 R,
                 (if U.Below (F64 (Atoms.Value), F64 (Atoms.Std_Dev), 0.0)
                  then "atoms"
                  else ""),
                 (if abs D <= 2.0 * Sd
                  then
                    "d = 0.113 + 0.0032 atoms - sum is within 2 std_dev of 0"
                  else ""));
         end;
      end;
   end Joback_Pc;
end Ricemath_Chem_Props.Joback;
