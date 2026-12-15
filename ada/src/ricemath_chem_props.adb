with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Chem_Props
  with SPARK_Mode => On
is

   function Invalid (Name : String; Reason : String) return Error is
   begin
      return
        (Kind          => Invalid_Input,
         Name_Length   => Name'Length,
         Reason_Length => Reason'Length,
         Name          => Name,
         Reason        => Reason);
   end Invalid;

   function Absent (Reason : String) return Error is
   begin
      return
        (Kind          => No_Value,
         Name_Length   => 0,
         Reason_Length => Reason'Length,
         Name          => "",
         Reason        => Reason);
   end Absent;

   function Message (E : Error) return String is
   begin
      if E.Kind = Invalid_Input then
         return "invalid input " & E.Name & ": " & E.Reason;
      else
         return "no value: " & E.Reason;
      end if;
   end Message;

   package body Numbers
     with SPARK_Mode => Off
   is
      package Math is new
        Ada.Numerics.Generic_Elementary_Functions (Long_Float);
      Zero     : constant Long_Float := Long_Float'Value ("0.0");
      Infinity : constant Long_Float :=
        Long_Float'Last * Long_Float'Value ("2.0");
      function Fail (E : Error) return Result
      is ((False, E.Kind, E.Name_Length, E.Reason_Length, E));
      function Pack (R : Result) return Numeric_Result is
      begin
         if R.Ok then
            return (True, Invalid_Input, 0, 0, Long_Float (R.Item));
         end if;
         return (False, R.Kind, R.Name_Length, R.Reason_Length, R.Err);
      end Pack;
      function Check
        (Name     : String;
         X        : Long_Float;
         Positive : Boolean := True;
         Limit    : Long_Float := Long_Float'Last) return Numeric_Result
      is
         Finite : constant Boolean :=
           X >= -Long_Float'Last and X <= Long_Float'Last;
      begin
         if not Finite or else (Positive and then X <= 0.0) then
            declare
               E : constant Error :=
                 Invalid
                   (Name,
                    (if Positive
                     then "must be finite and greater than 0"
                     else "must be finite"));
            begin
               return (False, E.Kind, E.Name_Length, E.Reason_Length, E);
            end;
         elsif X > Limit then
            declare
               E : constant Error :=
                 Invalid (Name, "must not exceed the critical temperature");
            begin
               return (False, E.Kind, E.Name_Length, E.Reason_Length, E);
            end;
         end if;
         return (True, Invalid_Input, 0, 0, X);
      end Check;
      function Finish
        (X : Long_Float; Positive : Boolean := True) return Result
      is
         Min_Normal : constant Long_Float :=
           Long_Float (Real'Machine_Radix)**(Real'Machine_Emin - 1);
         R          : Real;
      begin
         if Positive and then not (X >= 0.0) then
            return
              Fail
                (Absent
                   ("the result is less than 0: "
                    & "the arguments are outside the range of the method"));
         elsif not (X >= -Long_Float'Last and X <= Long_Float'Last) then
            return
              Fail (Absent ("the result is not a finite value of the type"));
         end if;
         R := Real'Machine (Real (X));
         if not (R >= -Real'Last and R <= Real'Last) then
            return
              Fail (Absent ("the result is not a finite value of the type"));
         elsif X /= 0.0 and then abs (Long_Float (R)) < Min_Normal then
            return
              Fail
                (Absent
                   ("the result is below the smallest normal value of the type"));
         end if;
         return (True, Invalid_Input, 0, 0, R);
      exception
         when Constraint_Error =>
            return
              Fail (Absent ("the result is not a finite value of the type"));
      end Finish;
      function Power (X, Y : Long_Float) return Long_Float is
      begin
         if Y = 0.0 then
            return 1.0;
         elsif X = 0.0 then
            return (if Y > 0.0 then 0.0 else Infinity);
         else
            return Math."**" (X, Y);
         end if;
      exception
         when Constraint_Error =>
            return Infinity;
         when Ada.Numerics.Argument_Error =>
            return Zero / Zero;
      end Power;
      function Exponential (X : Long_Float) return Long_Float is
      begin
         return Math.Exp (X);
      exception
         when Constraint_Error =>
            return (if X < 0.0 then 0.0 else Infinity);
      end Exponential;
      function Ratio
        (X : Long_Float; Hyperbolic_Sine : Boolean) return Long_Float
      is
         H : Long_Float;
      begin
         H := (if Hyperbolic_Sine then Math.Sinh (X) else Math.Cosh (X));
         return (if H > Long_Float'Last then 0.0 else X / H);
      exception
         when Constraint_Error =>
            return 0.0;
      end Ratio;
   end Numbers;

end Ricemath_Chem_Props;
