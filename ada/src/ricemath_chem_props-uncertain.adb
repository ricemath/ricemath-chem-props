with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Chem_Props.Uncertain
  with SPARK_Mode => Off
is

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   Infinity : constant Long_Float :=
     Long_Float'Last * Long_Float'Value ("2.0");

   function Image (N : Note) return String
   is (case N.Kind is
         when No_Note     => "",
         when Near_Limit  => "near_limit: " & N.Text (1 .. N.Text_Length),
         when Unavailable => "unavailable: " & N.Text (1 .. N.Text_Length));

   function Make_Note (Kind : Note_Kind; Text : String) return Note is
      Length : constant Natural := Natural'Min (Text'Length, 96);
      Result : Note;
   begin
      Result.Kind := Kind;
      Result.Text_Length := Length;
      Result.Text (1 .. Length) :=
        Text (Text'First .. Text'First + Length - 1);
      return Result;
   end Make_Note;

   function Available (O : Output) return Boolean
   is (O.Is_Available);

   function Value (O : Output) return Real is
   begin
      if not O.Is_Available then
         raise Unavailable_Value with Image (O.Info);
      end if;
      return O.Nominal;
   end Value;

   function Std_Dev (O : Output) return Real is
   begin
      if not O.Is_Available then
         raise Unavailable_Value with Image (O.Info);
      end if;
      return O.Deviation;
   end Std_Dev;

   function Note_Of (O : Output) return Note
   is (O.Info);

   function Finite (X : Long_Float) return Boolean
   is (X = X and then abs X <= Long_Float'Last);

   procedure Check (Inputs : Measured_Array; R : Matrix_Access) is
   begin
      for M of Inputs loop
         declare
            S : constant Long_Float := Long_Float (M.Std_Dev);
         begin
            if not Finite (S) or else S < 0.0 then
               raise Uncertain_Error
                 with
                   Message
                     (Invalid ("std_dev", "must be finite and not negative"));
            end if;
         end;
      end loop;
      if R /= null then
         if R'Length (1) /= Inputs'Length or else R'Length (2) /= Inputs'Length
         then
            raise Uncertain_Error
              with Message (Invalid ("r", "must be n by n"));
         end if;
         for I in R'Range (1) loop
            for J in R'Range (2) loop
               declare
                  V : constant Long_Float := Long_Float (R (I, J));
               begin
                  if not Finite (V)
                    or else abs V > 1.0
                    or else V /= Long_Float (R (J, I))
                    or else (I = J and then V /= 1.0)
                  then
                     raise Uncertain_Error
                       with
                         Message
                           (Invalid
                              ("r",
                               "must be symmetric, unit diagonal, entries in -1 .. 1"));
                  end if;
               end;
            end loop;
         end loop;
      end if;
   end Check;

   --  The correlation of inputs I and J: 1 on the diagonal, 0 without a matrix.
   function Rho_Of (I, J : Positive; R : Matrix_Access) return Long_Float is
   begin
      if I = J then
         return 1.0;
      elsif R = null then
         return 0.0;
      end if;
      return Long_Float (R (I, J));
   end Rho_Of;

   function Scaled_Variance
     (C      : Gradient_Array;
      Inputs : Measured_Array;
      R      : Matrix_Access;
      M      : Long_Float) return Long_Float
   is
      W : Long_Float := 0.0;
   begin
      for I in C'Range loop
         for J in C'Range loop
            if Inputs (I).Std_Dev /= 0.0
              and then Inputs (J).Std_Dev /= 0.0
              and then C (I) /= 0.0
              and then C (J) /= 0.0
              and then Rho_Of (I, J, R) /= 0.0
            then
               W :=
                 W
                 + (Long_Float (C (I)) * Long_Float (Inputs (I).Std_Dev) / M)
                   * (Long_Float (C (J)) * Long_Float (Inputs (J).Std_Dev) / M)
                   * Rho_Of (I, J, R);
            end if;
         end loop;
      end loop;
      return W;
   end Scaled_Variance;

   function Linear_Std_Dev
     (C : Gradient_Array; Inputs : Measured_Array; R : Matrix_Access)
      return Long_Float
   is
      Sum : Long_Float := 0.0;
      Rho : Long_Float;
      M   : Long_Float := 0.0;
   begin
      for I in C'Range loop
         if Inputs (I).Std_Dev /= 0.0 and then C (I) /= 0.0 then
            M :=
              Long_Float'Max
                (M,
                 abs (Long_Float (C (I)) * Long_Float (Inputs (I).Std_Dev)));
         end if;
         for J in C'Range loop
            if I = J then
               Rho := 1.0;
            elsif R = null then
               Rho := 0.0;
            else
               Rho := Long_Float (R (I, J));
            end if;
            if Inputs (I).Std_Dev /= 0.0
              and then Inputs (J).Std_Dev /= 0.0
              and then C (I) /= 0.0
              and then C (J) /= 0.0
              and then Rho /= 0.0
            then
               Sum :=
                 Sum
                 + Long_Float (C (I))
                   * Long_Float (C (J))
                   * Long_Float (Inputs (I).Std_Dev)
                   * Long_Float (Inputs (J).Std_Dev)
                   * Rho;
            end if;
         end loop;
      end loop;
      if Finite (Sum) then
         return Math.Sqrt (Long_Float'Max (Sum, 0.0));
      elsif not Finite (M) then
         return Infinity;
      end if;
      declare
         W : constant Long_Float := Scaled_Variance (C, Inputs, R, M);
      begin
         --  A NaN is kept out of Long_Float'Max: it gives not available.
         if W /= W then
            return Infinity;
         end if;
         return M * Math.Sqrt (Long_Float'Max (W, 0.0));
      end;
   end Linear_Std_Dev;

   function Combine
     (Nominal  : Real;
      Gradient : Gradient_Array;
      Inputs   : Measured_Array;
      R        : Matrix_Access;
      Near     : String;
      Pole     : String := "") return Propagated
   is
      Result : Propagated (Gradient'Length) :=
        (Count => Gradient'Length, Result => <>, Gradient => Gradient);
   begin
      Check (Inputs, R);
      if Pole /= "" then
         Result.Result.Info := Make_Note (Unavailable, Pole);
         return Result;
      end if;
      declare
         Sd : constant Long_Float := Linear_Std_Dev (Gradient, Inputs, R);
      begin
         if not Finite (Sd) then
            Result.Result.Info :=
              Make_Note (Unavailable, "the standard deviation is not finite");
            return Result;
         end if;
         Result.Result.Is_Available := True;
         Result.Result.Nominal := Nominal;
         Result.Result.Deviation := Real (Sd);
         if Near /= "" then
            Result.Result.Info := Make_Note (Near_Limit, Near);
         end if;
      end;
      return Result;
   end Combine;

   function Build
     (Nominal  : Real;
      Gradient : Gradient_Array;
      Inputs   : Measured_Array;
      R        : Matrix_Access;
      Near     : String;
      Pole     : String := "") return Propagated
   is
      Safe   : Gradient_Array := Gradient;
      Spread : Boolean := False;
      Bad    : Boolean := False;
   begin
      Check (Inputs, R);
      for I in Gradient'Range loop
         if not Finite (Long_Float (Gradient (I))) then
            Bad := True;
            Safe (I) := 0.0;
         end if;
         if Inputs (I).Std_Dev > 0.0 then
            Spread := True;
         end if;
      end loop;
      if Bad then
         return
           Combine
             (Nominal, Safe, Inputs, R, "", "the slope is not finite here");
      elsif not Spread then
         return Combine (Nominal, Safe, Inputs, R, "");
      end if;
      return Combine (Nominal, Safe, Inputs, R, Near, Pole);
   end Build;

end Ricemath_Chem_Props.Uncertain;
