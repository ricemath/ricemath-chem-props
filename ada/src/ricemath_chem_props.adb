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

end Ricemath_Chem_Props;
